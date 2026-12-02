# context — 上下文检索插件

对话历史检索(ctxs skill)+ 只读 GitHub 检索(gh-mcp 远程 MCP,八检索工具 + graph 知识图三件套)。遥测查询(openobserve)在 dev 插件。

## skills(2)

| skill | 来源 | 用途 |
|-------|------|------|
| ctxs | 本仓(命令真源在 agent-primitives) | 已结束请求与历史对话检索 |
| gh-research | [gh-mcp 仓](https://github.com/raystyle/gh-mcp)官方原文逐字收录 | gh-mcp 十一工具的先例研究流程:定位(搜索)→ 理解(阅读)→ 分析(graph 知识图);含测试套件分析与错误指引 |

## ctxs skill

查已结束的请求与历史对话:`ls [agent]` 看请求头行,`ls <request_id>` 看单请求全链,`search` 跨请求全文检索。命令来自 agent-primitives(`uv tool install`,见 [share README](../share/README.md)),底层引擎为 ClickHouse chdb llm 库。

## 远程 MCP(私有网络部署,ohmymcp fleet)

gh-mcp 以 Docker 容器跑在 fleet 主机上(Streamable HTTP);客户端零安装,装本插件即用,只需配环境变量。

| server | 工具 | 认证 |
|--------|------|------|
| gh-mcp | search_repositories / search_code / get_file_contents / search_issues / get_issue / search_pull_requests / get_pull_request(全只读) | `GH_MCP_BEARER_TOKEN`(预共享 token) |

## 客户端配置(装插件即接)

连接信息由插件的 `.mcp.json` 自动注册,只需在 `~/.claude/settings.json` 的 `env` 里放四个变量:

```json
{
  "env": {
    "GH_MCP_HOST": "100.64.0.4",
    "GH_MCP_BEARER_TOKEN": "<预共享 token>"
  }
}
```

未配置 token 时服务返回 unauthorized,插件面不炸。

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

## 环境变量

供客户端连接用(值须与服务端部署时一致):

| 变量 | 默认 | 用途 |
|------|------|------|
| `GH_MCP_HOST` | 100.64.0.4 | gh-mcp 服务地址 |
| `GH_MCP_BEARER_TOKEN` | — | 预共享 token,与服务端 `GH_MCP_BEARER_TOKEN` 同值 |

遥测写入与查询(OTel SDK → OTLP → openobserve SQL)见 [dev 插件 telemetry skill](../dev/skills/openobserve/SKILL.md)。
