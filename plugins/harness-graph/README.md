# harness-graph — 研究文档库

`.research/` = relate markdown 图库:节点是笔记、`[[wikilink]]` 是关系、Cypher 是查询语言。gh 先例调研沉淀于此,Requirement 为根,每次研究任务入档即索引。

| 面 | 内容 |
|---|---|
| MCP(harness-research) | `relate serve --database <项目>/.research --snapshot-format markdown --checkpoint-interval-secs 60 --mcp stdio`(stdio 挂本会话;env 形旗标,见 plugin.json) |
| skill(graph) | 建模套路(研究图/依赖/坑位)、读写形、单进程边界、`.research/` 磁盘形 |
| skill(research) | 调研工作流(gh 搜先例→沉淀为图,需求为根)+ 库 Cypher 操作(读写形/归档规约/四结构/边界坑) |

任务流程库在 [harness-flow](../harness-flow/README.md)(`.flow/`,flow MCP)。

前提:本机装官方 relate(`irm https://relatedb.ai/install.ps1 | iex`);无 relate 时 MCP 起不来,skill 里给了 CLI 兜底形。
