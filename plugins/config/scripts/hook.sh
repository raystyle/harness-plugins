#!/usr/bin/env bash
# hook 派发薄壳(0.3.0):plugin.json 三注册的统一入口,实现在 Rust 单二进制
# harness-call(退出纪律/fail-open/运行日志全在二进制内,参考 ratchet 设计)。
# 解析顺序:预部署稳定位 ~/.config/harness-plugins/bin/harness-call(setup
# 装的最新)→ 仓内 target(开发态);两者皆缺时静默放行(hook 绝不挡道)。
set -uo pipefail

name="${1:-}"

stable="$HOME/.config/harness-plugins/bin/harness-call"
repo_bin="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../crates/harness-call" 2>/dev/null && pwd)/target/release/harness-call"

if [ -f "$stable" ]; then
  exec "$stable" hook "$name"
elif [ -f "$repo_bin" ]; then
  exec "$repo_bin" hook "$name"
elif [ -f "$repo_bin.exe" ]; then
  exec "$repo_bin.exe" hook "$name"
fi
# 二进制缺失(未跑 setup 的首装窗口):静默放行
exit 0
