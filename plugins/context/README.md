# context — 上下文检索插件

对话历史(ctxs skill)+ 两个远程 MCP:gh-mcp(只读 GitHub 检索七工具)+ openobserve(遥测查询)。

## ctxs skill

查已结束的请求与历史对话:`ls [agent]` 看请求头行,`ls <request_id>` 看单请求全链,`search` 跨请求全文检索。命令来自 agent-primitives(`uv tool install`,见 [share README](../share/README.md)),底层引擎为 ClickHouse chdb llm 库。

## 远程 MCP(私有网络部署,ohmymcp fleet)

两个服务端都以 Docker 容器跑在 fleet 主机上(Streamable HTTP);客户端零安装,装本插件即用,只需配环境变量。

| server | 工具 | 认证 |
|--------|------|------|
| gh-mcp | search_repositories / search_code / get_file_contents / search_issues / get_issue / search_pull_requests / get_pull_request(全只读) | `GH_MCP_BEARER_TOKEN`(预共享 token) |
| openobserve | SearchSQL / GetLatestTraces(遥测查询) | `OPENOBSERVE_AUTH_TOKEN`(`Basic <base64>`) |

## 客户端配置(装插件即接)

连接信息由插件的 `.mcp.json` 自动注册,只需在 `~/.claude/settings.json` 的 `env` 里放四个变量:

```json
{
  "env": {
    "GH_MCP_HOST": "100.64.0.4",
    "GH_MCP_BEARER_TOKEN": "<预共享 token>",
    "OPENOBSERVE_URL": "http://100.64.0.4:5080",
    "OPENOBSERVE_AUTH_TOKEN": "Basic <base64>"
  }
}
```

未配置 token 时服务返回 unauthorized,插件面不炸;`OPENOBSERVE_ORG` 可选,默认 `default`。

## 服务端部署(fleet 主机,一次性)

**gh-mcp**([raystyle/gh-mcp](https://github.com/raystyle/gh-mcp),八只读检索工具 + graph 知识图三件套):

```bash
docker run -d --name gh-mcp -p 8080:8080 \
  -e GITHUB_PAT=<GitHub token,提升限额/解锁 search_code> \
  -e GH_MCP_BEARER_TOKEN=<客户端要发的 token> \
  -v gh-mcp-data:/app/data \
  ghcr.io/raystyle/gh-mcp:0.4
```

本地 stdio 形亦可:`uv tool install git+https://github.com/raystyle/gh-mcp`。生产配置(重启策略/watchtower/OTel 观测)见其仓 `docker-compose.yml`。

graph 三件套(对单仓做深度分析时用,与七检索工具同 server):`graph_build` 把 `owner/repo` 建成知识图(节点=函数/文件/配置,带社区聚类,返回句柄),`graph_query` 按句柄 + 自然语言问题取相关子图,`graph_list` 列已建图。例:对某仓 `graph_build` 后问"X 功能的调用链路涉及哪些文件"——大仓检索比逐文件 `get_file_contents` 高效得多。图状态持久在容器 `/app/data` 卷,重建即刷新。

**openobserve**:见 [ohmymcp](https://github.com/raystyle/ohmymcp) 仓 `services/openobserve/` 的 compose 与凭据模板(ingest 凭据在 `clients/otlp.env`)。

## 环境变量

供客户端连接用(值须与服务端部署时一致):

| 变量 | 默认 | 用途 |
|------|------|------|
| `GH_MCP_HOST` | 100.64.0.4 | gh-mcp 服务地址 |
| `GH_MCP_BEARER_TOKEN` | — | 预共享 token,与服务端 `GH_MCP_BEARER_TOKEN` 同值 |
| `OPENOBSERVE_URL` | <http://100.64.0.4:5080>(与官方 openobserve SDK 环境变量同名) | 查询/写入端点 |
| `OPENOBSERVE_ORG` | default | 组织 |
| `OPENOBSERVE_AUTH_TOKEN` | — | `Basic <base64>`,SDK 同名 |

遥测写入(与查询分开):各语言项目用 OTel 标准 SDK(OTLP http/protobuf)推 `OTEL_EXPORTER_OTLP_ENDPOINT=$OPENOBSERVE_URL/api/<org>`;ingest 凭据见 ohmymcp 仓 `services/openobserve/clients/otlp.env` 模板。
