# context — 上下文检索插件

对话历史(ctxs skill)+ 远程 MCP 双子:gh-mcp(只读 GitHub 检索七工具)+ openobserve(遥测查询)。

## ctxs skill

查已结束的请求与历史对话:`ls [agent]` 看请求头行,`ls <request_id>` 看单请求全链,`search` 跨请求全文检索。命令来自 agent-primitives(`uv tool install`,见 [share README](../share/README.md)),底层引擎为 ClickHouse chdb llm 库。

## MCP 双子(远程,ohmymcp fleet 部署,lan-Linux tailnet)

| server | 工具 | 认证 |
|--------|------|------|
| gh-mcp | search_repositories / search_code / get_file_contents / search_issues / get_issue / search_pull_requests / get_pull_request(全只读) | `GH_MCP_BEARER_TOKEN`(预共享 token) |
| openobserve | SearchSQL / GetLatestTraces(遥测查询) | `OPENOBSERVE_AUTH_TOKEN`(`Basic <base64>`) |

## 环境变量

| 变量 | 默认 | 用途 |
|------|------|------|
| `GH_MCP_HOST` | 100.64.0.4 | gh-mcp 服务地址 |
| `GH_MCP_BEARER_TOKEN` | — | 预共享 token |
| `OPENOBSERVE_URL` | <http://100.64.0.4:5080>(与官方 openobserve SDK 环境变量同名) | 查询/写入端点 |
| `OPENOBSERVE_ORG` | default | 组织 |
| `OPENOBSERVE_AUTH_TOKEN` | — | `Basic <base64>`,SDK 同名 |

变量放 `~/.claude/settings.json` 的 `env` 里,不进本仓;未配置 token 时服务返回 unauthorized,插件面不炸。

遥测写入(与查询分开):各语言项目用 OTel 标准 SDK(OTLP http/protobuf)推 `OTEL_EXPORTER_OTLP_ENDPOINT=$OPENOBSERVE_URL/api/<org>`;ingest 凭据见 ohmymcp 仓 `services/openobserve/clients/otlp.env` 模板。
