#!/usr/bin/env bash
# harness-call 部署器(状态栏渲染 + hook 派发 + evo 工具,单二进制)。
# 三平台(Git Bash/WSL/macOS/Linux)通用:
#   1. cargo build --release 源码构建(target 钉在 crate 内,repo/缓存两种
#      部署形产物路径一致;无 cargo 时可用预投放二进制 scripts/bin/harness-call)
#   2. 部署 bin/harness-call + 渲染入口 + runtimes.json 探测清单
#   3. settings 接线:statusLine + SessionEnd 归档(裸命令,零本机路径)+
#      项目级记忆归档 + gitignore 会话实体
# 二进制子命令面:harness-call(渲染)/ hook <name> / evo trace|graph|lint
# 用法:bash <本脚本>(装好 config@harness-plugins 后跑一次,升版后重跑)
set -euo pipefail

plugin_root="${CLAUDE_PLUGIN_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
deploy_dir="$HOME/.config/harness-plugins"
bin_dir="$deploy_dir/bin"
settings_file="$HOME/.claude/settings.json"
mkdir -p "$bin_dir"

# ── 1. 构建 ──
crate_dir="$plugin_root/statusline"
if [ ! -f "$crate_dir/Cargo.toml" ]; then
  echo "setup: 缺 Rust crate($crate_dir/Cargo.toml,需 config ≥0.3.0)" >&2
  exit 1
fi
exe=""
if command -v cargo >/dev/null 2>&1; then
  (cd "$crate_dir" && cargo build --release --quiet --target-dir "$crate_dir/target")
  exe="$crate_dir/target/release/harness-call"
  if [ ! -f "$exe" ]; then
    exe="$exe.exe"
  fi
elif [ -f "$plugin_root/scripts/bin/harness-call" ]; then
  # 预投放二进制(CI 构建产物,免 Rust 环境的机器用)
  exe="$plugin_root/scripts/bin/harness-call"
else
  echo "setup: 无 cargo 且无预构建二进制(装 Rust:https://rustup.rs,或投放 $plugin_root/scripts/bin/harness-call)" >&2
  exit 1
fi
[ -f "$exe" ] || { echo "setup: 构建产物缺失:$exe" >&2; exit 1; }
# 统一部署名 harness-call(无 .exe 后缀;Windows 下 PE 内容与名字无关,bash exec 直吃)
cp -f "$exe" "$bin_dir/harness-call"
# PATH 接线:harness-call 直呼名(SessionEnd hook 的 command 是裸命令,三平台
# settings 无本机路径)。ln -f 免拷两份;失败退 cp。用户级 bin 目录:
#   ~/.local/bin(Linux/macOS 惯例)或 ~/.config/harness-plugins/bin 兜底
path_bin="$HOME/.local/bin"
[ -d "$path_bin" ] || mkdir -p "$path_bin"
if [ "$path_bin" != "$bin_dir" ]; then
  ln -f "$bin_dir/harness-call" "$path_bin/harness-call" 2>/dev/null \
    || cp -f "$bin_dir/harness-call" "$path_bin/harness-call"
fi
case ":$PATH:" in
  *":$path_bin:"*) : ;;
  *) echo "setup: 注意 $path_bin 不在 PATH——SessionEnd hook 裸命令需要它;请把它加进 shell rc" >&2 ;;
esac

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

# ── 4. settings 接线(保留其余字段;幂等;三平台)──
# statusline 与 SessionEnd 都指稳定部署位(~/.config/harness-plugins/,三平台
# 同形),settings 里无本机仓路径——跨机拷贝/同步不破。
content="{}"
[ -f "$settings_file" ] && content=$(cat "$settings_file")
cmd="bash $deploy_dir/harness-call-render.sh"
tmp_file="${settings_file}.tmp.$$"
printf '%s' "$content" | jq --indent 2 \
  --arg cmd "$cmd" \
  '. + { "statusLine": { "type": "command", "command": $cmd, "padding": 1 },
       "hooks": ((.hooks // {}) + {
         "SessionEnd": [
           {
             "hooks": [
               {
                 "type": "command",
                 "command": "harness-call hook session-archive",
                 "timeout": 10
               }
             ]
           }
         ]
       }) }' \
  > "$tmp_file" && mv "$tmp_file" "$settings_file"
echo "statusline 已切 harness-call(Rust 单二进制):$cmd"
echo "SessionEnd 会话归档已注册(全局,直呼 PATH 上的 harness-call;HC_SESSION_ARCHIVE=0 可关)"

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

# ── 6. 会话归档实体不进 git(gitignore 条目;幂等)──
if [ -d .git ] && [ -f .gitignore ] && ! grep -qx '.claude/sessions/*.jsonl' .gitignore 2>/dev/null; then
  printf '\n.claude/sessions/*.jsonl\n' >> .gitignore
  echo "已加 .gitignore:.claude/sessions/*.jsonl"
fi
