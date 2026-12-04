#!/usr/bin/env bash
# harness-call 部署器(状态栏渲染 + hook 派发 + evo 工具,单二进制)。
# 三平台(Git Bash/WSL/macOS/Linux)通用:
#   1. cargo build --release 源码构建(target 钉在 crate 内,repo/缓存两种
#      部署形产物路径一致;无 cargo 时可用预投放二进制 scripts/bin/harness-call)
#   2. 部署 bin/harness-call + 渲染入口 + runtimes.json 探测清单
#   3. settings 接线:statusLine(裸命令,零本机路径)+
#      项目级记忆归档 + gitignore 会话实体
# 二进制子命令面(摊平形,0.3.14 起):harness-call(渲染)/ hook <name>
#   (bash-fix/tool-hint-fail/tool-hint-post/runtime-detect/session-archive)/ trace / graph / lint
#   / adr / release / flow(DAG 任务流程控制,0.3.23 起)
# SessionEnd(session-archive)由 plugin.json 插件注册面接管(0.3.4 起),
# 不再写全局 settings。
# 回看 2026-12-03:hookctl 增环境快照面(目录型变量死目录点名)与 evo.rs
#   死 run() 清除——均不改部署面(本脚本只拷二进制),无需改动。
# 回看 2026-12-03(2):tool-hint 增 python 面(python/pip 失败且无 uv →
#   uv-tool skill 提示)——同样不改部署面,无需改动。
# 回看 2026-12-03(3):services.rs LSP 显示名改语言面(pwsh/golang/...)——
#   纯渲染面,部署面无改动。
# 回看 2026-12-04:tool-hint-post 增 powershell→pwsh 成功面提示——hook 行为
#   增强,二进制重跑 setup 即得;命令面/部署面无改动。
# 回看 2026-12-04(2):新 hook md-guard(PreToolUse Edit|Write|MultiEdit,
#   项目 md 白名单编辑时点门)——二进制重跑 setup 即得;部署面无改动。
# 回看 2026-12-04(3):md_governance glob 形判例入档(注释+测试)——纯
#   文档/测试面,部署面无改动。
# 回看 2026-12-04(4):adr 命令面退役(内容迁 brain-md vault,流程编排留
#   flow)——二进制子命令少一个,部署面无改动(本脚本只拷二进制)。
# 用法:bash <本脚本>(装好 config@harness-plugins 后跑一次,升版后重跑)
set -euo pipefail

plugin_root="${CLAUDE_PLUGIN_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
deploy_dir="$HOME/.config/harness-plugins"
bin_dir="$deploy_dir/bin"
settings_file="$HOME/.claude/settings.json"
mkdir -p "$bin_dir"

# ── 1. 构建 ──
crate_dir="$plugin_root/../../crates/harness-call"
# 0.3.10 起 crate 迁仓级 crates/harness-call(原 plugins/config/statusline)。
# 源码缺位(插件缓存形)不致命——预投放二进制可兜;两者皆无才红。
exe=""
# 平台 triple(预投放二进制按 triple 分目录;rustc 缺席时 uname 推)
triple="$(rustc -vV 2>/dev/null | awk '/^host:/ {print $2}')"
if [ -z "$triple" ]; then
  case "$(uname -s)/$(uname -m)" in
    MINGW*|MSYS*|CYGWIN*/*) triple="x86_64-pc-windows-msvc" ;;
    Linux/x86_64)           triple="x86_64-unknown-linux-gnu" ;;
    Linux/aarch64)          triple="aarch64-unknown-linux-gnu" ;;
    Darwin/arm64)           triple="aarch64-apple-darwin" ;;
    Darwin/*)               triple="x86_64-apple-darwin" ;;
    *) triple="unknown" ;;
  esac
fi
if [ -f "$crate_dir/Cargo.toml" ] && command -v cargo >/dev/null 2>&1; then
  # 有源码有 cargo:本地构建(开发态/主仓机,升级即得最新)
  (cd "$crate_dir" && cargo build --release --quiet)
  exe="$(cd "$crate_dir/../.." && pwd)/target/release/harness-call"
  if [ ! -f "$exe" ]; then
    exe="$exe.exe"
  fi
elif [ -n "$triple" ] && { [ -f "$plugin_root/scripts/bin/$triple/harness-call" ] || [ -f "$plugin_root/scripts/bin/$triple/harness-call.exe" ]; }; then
  # 预投放二进制(drop-binary.sh 投的,随插件包分发;插件缓存无源码时走它)
  exe="$plugin_root/scripts/bin/$triple/harness-call"
  [ -f "$exe" ] || exe="$exe.exe"
elif [ -f "$plugin_root/scripts/bin/harness-call" ]; then
  # 旧平铺形(兼容;0.3.25 前的投放)
  exe="$plugin_root/scripts/bin/harness-call"
else
  echo "setup: 无源码(插件缓存形)且无本平台($triple)预投放二进制" >&2
  echo "  三选一:装 Rust(rustup.rs)本地构建 / 仓内跑 drop-binary.sh 投放 / CI artifact 拷 plugins/config/scripts/bin/$triple/" >&2
  exit 1
fi
[ -f "$exe" ] || { echo "setup: 构建产物缺失:$exe" >&2; exit 1; }
# 部署 ~/.config/harness-plugins/bin(渲染入口走它;hook 由 plugin.json 经
# hook.sh 解析,预部署位优先)。统一无后缀名。
cp -f "$exe" "$bin_dir/harness-call"

# ── 2. 部署 runtime 探测清单(随版刷新;local 覆盖件用户自持不动)──
if [ -f "$plugin_root/runtimes.json" ]; then
  cp -f "$plugin_root/runtimes.json" "$deploy_dir/runtimes.json"
fi

# ── 3. 稳定渲染入口 ──
mkdir -p "$deploy_dir"
cat > "$deploy_dir/harness-call-render.sh" <<'EOF'
#!/usr/bin/env bash
# harness-call 稳定渲染入口:settings.json 的 statusLine.command 指本文件,
# 实际渲染交同目录 bin/harness-call(Rust 二进制,setup-harness-call.sh 负责更新)。
exec "$(dirname "$0")/bin/harness-call"
EOF
chmod +x "$deploy_dir/harness-call-render.sh"

# ── 4. settings 接线(仅 statusline;保留其余字段;幂等)──
# SessionEnd(session-archive)不再写全局 settings:0.3.4 起由 plugin.json 插件
# 注册面接管(`bash ${CLAUDE_PLUGIN_ROOT}/scripts/hook.sh session-archive`),
# 路径跨机恒稳,免 ~/.local/bin PATH 依赖。老版本 setup 写进 settings 的
# SessionEnd 残留条目在此撤除(幂等)。
content="{}"
[ -f "$settings_file" ] && content=$(cat "$settings_file")
cmd="bash $deploy_dir/harness-call-render.sh"
tmp_file="${settings_file}.tmp.$$"
printf '%s' "$content" | jq --indent 2 \
  --arg cmd "$cmd" \
  'del(.hooks.SessionEnd) + { "statusLine": { "type": "command", "command": $cmd, "padding": 1 } }' \
  > "$tmp_file" && mv "$tmp_file" "$settings_file"
echo "statusline 已切 harness-call(Rust 单二进制):$cmd"
echo "SessionEnd 会话归档 = 插件注册面(plugin.json,0.3.4 起);settings 残留已清"

# ── 5. 项目级记忆归档(autoMemoryDirectory → <项目>/.claude/memory)──
# 全局设置只能一个路径,记忆跟项目走必须每项目落 settings.local.json;
# setup 在哪个项目跑就接哪个(幂等,已有则不动)。
# 路径写 Windows 形(claude code 自身解析;MSYS 形它不认)。
proj_settings=".claude/settings.local.json"
if [ ! -f "$proj_settings" ] || ! grep -q "autoMemoryDirectory" "$proj_settings" 2>/dev/null; then
  proj_mem="$PWD/.claude/memory"
  mkdir -p "$proj_mem" .claude
  if [ -f "$proj_settings" ]; then
    pc=$(cat "$proj_settings")
  else
    pc="{}"
  fi
  pt="${proj_settings}.tmp.$$"
  # Windows 形:pwd -W 是 Git Bash 的 Windows 盘符输出;非 Git Bash 退 pwd
  win_pwd=$(cd "$PWD" && pwd -W 2>/dev/null || pwd)
  printf '%s' "$pc" | jq --indent 2 --arg d "$win_pwd/.claude/memory" \
    '. + { "autoMemoryDirectory": $d }' > "$pt" && mv "$pt" "$proj_settings"
  echo "记忆归档已接本项目:$win_pwd/.claude/memory"
else
  echo "记忆归档已配(本项目),跳过"
fi

# ── 6. 会话归档实体不进 git(gitignore 条目;幂等 + 去重)──
# autocrlf 检出的 .gitignore 行尾是 CRLF,直接 grep -qx 匹配不上带 \r 的行
# (harness-plugins 实抓:同条目重复追加 6 次)。先剥 \r 再查,且清掉历史重复。
if [ -d .git ] && [ -f .gitignore ]; then
  if tr -d '\r' < .gitignore | grep -qx '.claude/sessions/\*.jsonl'; then
    if [ "$(tr -d '\r' < .gitignore | grep -cx '.claude/sessions/\*.jsonl')" -gt 1 ]; then
      dedup="$(mktemp)"
      tr -d '\r' < .gitignore | awk 'NR==1 || $0 != prev { print } { prev = $0 }' > "$dedup"
      printf '%s\n' "$(cat "$dedup")" > .gitignore
      rm -f "$dedup"
      echo "已去重 .gitignore 的 sessions 条目"
    fi
  else
    printf '\n.claude/sessions/*.jsonl\n' >> .gitignore
    echo "已加 .gitignore:.claude/sessions/*.jsonl"
  fi
  # hook runlog / 版本缓存 / statusline 哨兵等操作数据(0.3.24 起落项目态)
  if ! tr -d '\r' < .gitignore | grep -qx '.claude/state/'; then
    printf '.claude/state/\n' >> .gitignore
    echo "已加 .gitignore:.claude/state/"
  fi
fi

# ── 7. 插件附属工具检测与安装指导(检测必装,指导给命令不自动装)──
echo ""
echo "── 插件附属工具检测 ──"
check_tool() {
  if command -v "$1" >/dev/null 2>&1; then
    echo "  ✓ $1 已装($(command -v "$1"))"
  else
    echo "  ✗ $1 未装 — $2"
  fi
}
check_tool files "uv tool install git+https://github.com/raystyle/agent-primitives.git(五原语命令)"
check_tool alint "cargo install alint(或 curl -fsSL https://alint.org/install.sh | bash;evo lint 外部门)"
check_tool rumdl "cargo install rumdl --locked(markdown 结构门)"
check_tool jq "winget install jqlang.jq(setup 自身依赖)"
check_tool hc "herdr-core 终端编排台(Windows:winget 或 releases 页;Unix:curl -fsSL https://releases.herdr.dev/core/install.sh | sh 形,以官网为准)"
check_tool herdr-app "herdr 桌面窗口(Windows:powershell/pwsh -c \"irm https://releases.herdr.dev/app/install.ps1 | iex\";Unix:curl -fsSL https://releases.herdr.dev/app/install.sh | sh)"
echo "  (未装的按命令装;装完重跑本脚本刷新检测)"
