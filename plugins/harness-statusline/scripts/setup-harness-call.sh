#!/usr/bin/env bash
# harness-call 部署器(harness-statusline 插件):构建 + 部署 + statusline 接线。
# 用法:装好 config 插件后跑一次(升版后重跑)。
#   bash plugins/config/scripts/setup-harness-call.sh
set -euo pipefail

plugin_root="${CLAUDE_PLUGIN_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
deploy_dir="$HOME/.config/harness-plugins"
bin_dir="$deploy_dir/bin"
settings_file="$HOME/.claude/settings.json"
mkdir -p "$bin_dir"

# ── 1. 构建 ──
crate_dir="$plugin_root/../../crates/harness-call"
exe=""
if command -v cargo >/dev/null 2>&1; then
  echo "── cargo build --release ──"
  (cd "$crate_dir/../.." && cargo build --release --quiet)
  exe="$(cd "$crate_dir/../.." && pwd)/target/release/harness-call"
else
  # 预投放二进制(仓内 scripts/bin/<triple>/)
  for pre in "$plugin_root/scripts/bin/"*/harness-call; do
    [ -f "$pre" ] && exe="$pre" && break
  done
  if [ -z "$exe" ]; then
    echo "setup: 无 cargo 且无预投放二进制——装 Rust(rustup)后重跑,或投放产物到 scripts/bin/<triple>/" >&2
    exit 1
  fi
fi

# ── 2. 部署 ──
cp -f "$exe" "$bin_dir/harness-call"
echo "二进制已部署:$bin_dir/harness-call($("$bin_dir/harness-call" version 2>/dev/null || echo '?')"

# ── 3. statusline 接线(幂等;保留 settings 其余字段)──
render_entry="$bin_dir/harness-call-render.sh"
cat > "$render_entry" <<'ENTRY'
#!/usr/bin/env bash
exec "$HOME/.config/harness-plugins/bin/harness-call" "$@"
ENTRY
chmod +x "$render_entry"

if [ -f "$settings_file" ] && command -v jq >/dev/null 2>&1; then
  tmp="$settings_file.tmp.$$"
  if jq --arg c "$render_entry" '. + { "statusLine": { "type": "command", "command": $c } }' \
     "$settings_file" > "$tmp" 2>/dev/null; then
    mv -f "$tmp" "$settings_file"
    echo "statusLine 已接线:$render_entry"
  else
    rm -f "$tmp"
    echo "warn: settings.json 更新失败(手动把 statusLine.command 指向 $render_entry)" >&2
  fi
else
  echo "提示:settings.json 或 jq 缺位——手动把 statusLine.command 指向 $render_entry" >&2
fi

# ── 4. 工具检测(信息面;缺什么给装法)──
echo ""
echo "── 附属工具检测 ──"
check_tool() {
  if command -v "$1" >/dev/null 2>&1; then
    echo "  ✓ $1 已装"
  else
    echo "  ✗ $1 未装 — $2"
  fi
}
check_tool jq "winget install jqlang.jq(setup 依赖)"
check_tool git "https://git-scm.com"
echo ""
echo "setup 完成。hook 由插件注册(plugin.json),statusline 即刻生效。"
