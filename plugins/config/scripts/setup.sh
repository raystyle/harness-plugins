#!/usr/bin/env bash
# 兼容壳(0.3.0 起):statusline 部署由 setup-harness-call.sh 负责(Rust 单二进制)。
# 旧路径调用的存量文档/肌肉记忆转发的道保留。
exec bash "$(dirname "${BASH_SOURCE[0]}")/setup-harness-call.sh" "$@"
