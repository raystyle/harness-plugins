# harness-graph — 项目图数据笔记

项目根 `.graph/` = relate markdown 图库:节点是笔记、`[[wikilink]]` 是关系、Cypher 是查询语言。

| 面 | 内容 |
|---|---|
| MCP(mdgraph) | `relate serve --database <项目>/.graph/research --snapshot-format markdown --checkpoint-interval-secs 60 --mcp stdio`(研究文档库,stdio 挂本会话) |
| skill(graph) | 建模套路(代码/决策/资源图谱)、读写形、单进程边界、`.graph/` 磁盘形 |
| skill(research) | 需求调研工作流:gh 搜先例(仓库/代码/bug)→沉淀为图,需求为根(六边词汇表) |

前提:本机装官方 relate(`irm https://relatedb.ai/install.ps1 | iex`);无 relate 时 MCP 起不来,skill 里给了 CLI 兜底形。
