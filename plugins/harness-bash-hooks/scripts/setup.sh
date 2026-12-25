#!/usr/bin/env bash
# bash-hooks 插件:harness-call 二进制由 statusline 插件的 setup 部署(或本机 cargo)。
# 只装本插件时跑本脚本确保二进制在位。
set -euo pipefail
plugin_root="${CLAUDE_PLUGIN_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
bash "$plugin_root/../harness-statusline/scripts/setup-harness-call.sh" "$@"
