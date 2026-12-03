#!/usr/bin/env bash
# 预投放二进制:把仓内 target/release 产物拷进本插件 scripts/bin/<triple>/
# (随插件包分发——插件缓存里没有 crates/ 源码,LAN 机无 cargo 时 setup 走它)。
# 封版节奏:封版轮(ship flow report 节前)跑一次,每平台一份。
# 用法:bash plugins/config/scripts/drop-binary.sh [--force]
#   本机只投本平台;多平台 = CI artifact 下载后按 triple 名放入同目录。
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
plugin_root="$repo_root/plugins/config"
target="$repo_root/target/release"

# 平台 triple(rustc 有则直取;无则 uname 推——投放机通常有 rustc)
triple="$(rustc -vV 2>/dev/null | awk '/^host:/ {print $2}')"
if [ -z "$triple" ]; then
  case "$(uname -s)/$(uname -m)" in
    MINGW*|MSYS*|CYGWIN*/*) triple="x86_64-pc-windows-msvc" ;;
    Linux/x86_64)           triple="x86_64-unknown-linux-gnu" ;;
    Linux/aarch64)          triple="aarch64-unknown-linux-gnu" ;;
    Darwin/arm64)           triple="aarch64-apple-darwin" ;;
    Darwin/*)               triple="x86_64-apple-darwin" ;;
    *) echo "drop-binary: 认不出平台($(uname -s)/$(uname -m)),手工指定:直接拷到 scripts/bin/<triple>/"; exit 1 ;;
  esac
fi

bin="$plugin_root/scripts/bin/$triple"
src="$target/harness-call"
[ -f "$src" ] || src="$target/harness-call.exe"
[ -f "$src" ] || { echo "drop-binary: 无构建产物($target),先 cargo build --release"; exit 1; }

mkdir -p "$bin"
if [ -e "$bin/harness-call" ] || [ -e "$bin/harness-call.exe" ]; then
  if [ "${1:-}" != "--force" ]; then
    echo "drop-binary: $triple 已有投放(同版本则跳过;重投加 --force)"
    exit 0
  fi
fi
cp -f "$src" "$bin/"
echo "drop-binary: $triple ← $(basename "$src")($(du -h "$src" | cut -f1))"
echo "  位置:$bin/(随插件包分发,setup 免 cargo 直接用)"
