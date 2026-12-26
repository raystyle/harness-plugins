#!/usr/bin/env bash
# harness-call 部署器(harness-core 插件):构建 + 部署 + statusline 接线。
# 用法:装好 config 插件后跑一次(升版后重跑)。
#   bash plugins/harness-core/scripts/setup-harness-call.sh
set -euo pipefail

plugin_root="${CLAUDE_PLUGIN_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
deploy_dir="$HOME/.config/harness-plugins"
bin_dir="$deploy_dir/bin"
settings_file="$HOME/.claude/settings.json"
mkdir -p "$bin_dir"

# ── 1. 构建 ──
# crate 寻址三序:插件目录在仓结构内(开发态)> marketplace 克隆(缓存安装态)> 仓库根(手动开发)。
# 找不到源码时若部署位已有二进制则沿用并告警(不静默失败也不瞎覆盖),全无则报错退出。
exe=""
repo_root=""
for candidate in \
  "$plugin_root/../.." \
  "$HOME/.claude/plugins/marketplaces/harness-plugins" \
  "$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." 2>/dev/null && pwd)"; do
  if [ -f "$candidate/crates/harness-call/Cargo.toml" ]; then
    repo_root="$candidate"
    break
  fi
done
if [ -n "$repo_root" ]; then
  if ! command -v cargo >/dev/null 2>&1; then
    echo "setup: 有源码但无 cargo——装 Rust(rustup)后重跑" >&2
    [ -f "$bin_dir/harness-call" ] && echo "setup: 沿用现有二进制 $("$bin_dir/harness-call" version 2>/dev/null)" >&2
    exit 1
  fi
  echo "── cargo build --release(源:$repo_root)──"
  (cd "$repo_root" && cargo build --release --quiet)
  exe="$repo_root/target/release/harness-call"
else
  # 预投放二进制(仓内 scripts/bin/<triple>/)
  for pre in "$plugin_root/scripts/bin/"*/harness-call; do
    [ -f "$pre" ] && exe="$pre" && break
  done
  if [ -z "$exe" ]; then
    if [ -f "$bin_dir/harness-call" ]; then
      echo "setup: 无源码无预投放——沿用现有二进制 $("$bin_dir/harness-call" version 2>/dev/null)" >&2
      exit 0
    fi
    echo "setup: 无 cargo 无源码无预投放——装 Rust(rustup)后重跑,或投放产物到 scripts/bin/<triple>/" >&2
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
