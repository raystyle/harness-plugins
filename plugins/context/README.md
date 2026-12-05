# context — 上下文检索插件

只读 GitHub 检索(gh-research skill + gh-mcp 远程 MCP)+ 网页搜索抓取(search-fetch skill + servo-fetch MCP)。对话历史与意图分析走 OpenObserve 遥测(CC 原生遥测 logs 面,查询见 dev 插件 tlm skill;ctxs/ClickHouse 形已退役)。

## skills(3)

| skill | 来源 | 用途 |
|-------|------|------|
| search-fetch | 本仓(命令真源 servo-fetch) | 网页搜索与抓取:Bing 搜索(JS ETL 提链接)→ 网页正文(Readability);SPA 渲染/截图/全站爬;CLI+MCP 双命令面 |
| gh-research | [gh-mcp 仓](https://github.com/raystyle/gh-mcp)官方原文逐字收录 | gh-mcp 十一工具的先例研究流程:定位(搜索)→ 理解(阅读)→ 分析(graph 知识图);含测试套件分析与错误指引 |
| brain-md | 本仓(vault 在 lan-linux2) | 第二大脑 vault:跨项目知识/决策/研究笔记(brain.md MCP) |

## 远程 MCP(私有网络部署,[ohmymcp](https://github.com/raystyle/ohmymcp) fleet)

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

遥测写入与查询(OTel SDK → OTLP → openobserve SQL)见 [dev 插件 tlm skill](../dev/skills/tlm/SKILL.md)。
