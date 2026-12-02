#!/usr/bin/env bash
# harness-plugins 自主实现(2026-11-20);设计蓝本 = raystyle/claude-plugins statusline(同作者前作,功能面等价)
# 本仓维护:改动在此仓做,上游不回写
# Collect MCP/LSP service info, cache per session
# Called on SessionStart and PostToolUse (mcp__* matcher)
set -euo pipefail

input=$(cat | tr -d '\r')
session_id=$(echo "$input" | jq -r '.session_id // "unknown"' 2>/dev/null || echo "unknown")
tool_name=$(echo "$input" | jq -r '.tool_name // ""' 2>/dev/null || echo "")

svc_cache="/tmp/claude-statusline-services-${session_id}.cache"
mcp_cache="/tmp/claude-statusline-mcp-${session_id}.cache"

# ── Extract MCP server name from tool_name (mcp__<server>__<tool>) ──
# Plugin MCP tools: mcp__plugin_<name>_<key>__<tool> → show as <name>
# User MCP tools:  mcp__<server>__<tool> → show as <server>
if [[ "$tool_name" == mcp__* ]]; then
  rest="${tool_name#mcp__}"
  if [[ "$rest" == *"__"* ]]; then
    srv="${rest%__*}"
  else
    srv="$rest"
  fi

  # Strip plugin_ prefix for cleaner display
  if [[ "$srv" == plugin_* ]]; then
    srv="${srv#plugin_}"
    if [[ "$srv" == *_* ]]; then
      srv="${srv%_*}"
    fi
  fi

  existing=""
  [ -f "$mcp_cache" ] && existing=$(cat "$mcp_cache" 2>/dev/null || echo "")
  if [ -z "$existing" ]; then
    echo "$srv" > "$mcp_cache"
  elif ! echo "$existing" | grep -qx "$srv"; then
    echo "$existing"$'\n'"$srv" > "$mcp_cache"
  fi
fi

# ── Configured MCP servers from settings ──
# jq on Windows can't open MSYS paths; pipe content through stdin instead
config_servers=""
user_settings="$HOME/.claude/settings.json"
if [ -f "$user_settings" ]; then
  config_servers=$(cat "$user_settings" | jq -r '.mcpServers // {} | keys[]' 2>/dev/null || echo "")
fi

# 项目根三线索:hook 注入的 CLAUDE_PROJECT_DIR > stdin cwd(statusline 自足道
# 会传)> 进程 cwd。路径形可能是 Windows(D:/...)或 MSYS(/d/...),.mcp.json
# 探测两种都试。另向上爬最多三级找 .mcp.json(工作树深处会话常见)。
project_dir="${CLAUDE_PROJECT_DIR:-}"
if [ -z "$project_dir" ]; then
  project_dir=$(echo "$input" | jq -r '.cwd // .workspace.current_dir // empty' 2>/dev/null | tr -d '\r')
fi
if [ -z "$project_dir" ]; then
  project_dir=$(pwd)
fi
proj_servers=""
_pd="$project_dir"
for _i in 1 2 3; do
  _pd_unix=$(printf '%s' "$_pd" | sed 's|^\([A-Za-z]\):/|/\l\1/|')
  for _cand in "$_pd" "$_pd_unix"; do
    if [ -n "$_cand" ] && [ -f "$_cand/.mcp.json" ]; then
      proj_servers=$(cat "$_cand/.mcp.json" | jq -r '.mcpServers // {} | keys[]' 2>/dev/null || echo "")
      break 2
    fi
  done
  _pd=$(dirname "$_pd")
done
if [ -n "$proj_servers" ]; then
  config_servers=$(printf '%s\n%s' "$config_servers" "$proj_servers" | sed '/^$/d')
fi

# ── Merge configured + discovered via tool use ──
discovered=""
[ -f "$mcp_cache" ] && discovered=$(cat "$mcp_cache" 2>/dev/null || echo "")
all_servers=$(printf '%s\n%s' "$config_servers" "$discovered" | sed '/^$/d' | sort -u)

# ── Plugin scan: detect MCP and LSP from enabled plugins ──
# jq on Windows can't open MSYS paths; use grep + sed instead
lsp_display=""
mcp_display=""

# Get enabled plugin short names from settings (format: "name@marketplace": true)
enabled_names=""
if [ -f "$user_settings" ]; then
  enabled_names=$(cat "$user_settings" | sed -n 's/.*"\([^"@]*\)@[^"]*"[[:space:]]*:[[:space:]]*true.*/\1/p' 2>/dev/null || echo "")
fi

if [ -n "$enabled_names" ]; then
  _plugins_dir="$HOME/.claude/plugins"
  # 2026-12-02 spawn 数治理(状态栏 25-33s 实测定位):manifest 扫描原是
  # ~18 次串行 spawn(find/grep/cat/jq × 每插件),spawn 慢环境(网盘/杀软
  # 期 1-4s/次)下独占大头。改 node 单进程一次全扫:内建 fs 读取 + JSON.parse,
  # 零子进程。语义不变:enabled 名单过滤 + manifest mcpServers/lspServers 键 +
  # 插件根 .mcp.json 补充 + cache 树按版本取最新(语义数字比较 = ls -1v)。
  # marketplaces/ sparse 树兜底(2026-11-20 判例保留)。
  plugin_services=$(node "$(dirname "${BASH_SOURCE[0]}")/lib/scan-plugins.cjs" "$enabled_names" 2>/dev/null || echo "")

  # Merge plugin MCP into all_servers
  # grep returns 1 on no-match; under `set -e -o pipefail` that aborts the
  # script when no enabled plugin exposes MCP. Guard with `|| true`.
  plugin_mcp=$(echo "$plugin_services" | grep '^mcp:' | sed 's/^mcp://' | sort -u | sed '/^$/d' || true)
  if [ -n "$plugin_mcp" ]; then
    all_servers=$(printf '%s\n%s' "$all_servers" "$plugin_mcp" | sed '/^$/d' | sort -u)
  fi

  # Extract plugin LSP
  # Same no-match guard as plugin_mcp above.
  lsp_names=$(echo "$plugin_services" | grep '^lsp:' | sed 's/^lsp://' | sort -u | sed '/^$/d' || true)
  if [ -n "$lsp_names" ]; then
    lsp_display=$(echo "$lsp_names" | tr '\n' ' ' | sed 's/ *$//' | sed 's/  */ · /g')
  fi
fi

# ── MCP display ──
if [ -n "$all_servers" ]; then
  mcp_display=$(echo "$all_servers" | tr '\n' ' ' | sed 's/ *$//' | sed 's/  */ · /g')
fi

# ── Write cache (no formatting — let statusline.sh handle colors) ──
printf "MCP:%s\nLSP:%s" "$mcp_display" "$lsp_display" > "$svc_cache"
