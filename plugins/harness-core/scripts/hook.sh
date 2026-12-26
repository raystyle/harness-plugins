#!/usr/bin/env bash
# hook 薄壳:转发到 harness-call 二进制的 hook 派发。
# 解析序:预部署稳定位(setup 装)→ 仓内 target(开发态)→ 缺失静默放行(首装窗口零伤害)。
set -uo pipefail

name="$1"
deploy_bin="$HOME/.config/harness-plugins/bin/harness-call"
repo_bin="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)/../../target/release/harness-call"

if [ -f "$deploy_bin" ]; then
  exec "$deploy_bin" hook "$name"
elif [ -f "$repo_bin" ]; then
  exec "$repo_bin" hook "$name"
elif [ -f "$repo_bin.exe" ]; then
  exec "$repo_bin.exe" hook "$name"
fi
# 二进制缺失:静默放行
exit 0
