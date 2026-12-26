# harness-graph — 图数据两库

两个流程都靠图数据组织流程:**research 是树结构**(有根有序树:需求为根,发现分层悬挂,遍历即汇报序),**flow 是图结构**(有向有环:NEXT 定流程,BACK 记回连,节点 status 是状态)。一个插件两个 MCP:

| 库 | MCP | 目录 | 内容 |
|---|---|---|---|
| 研究文档库 | **research** | `.research/` | gh 先例调研沉淀,Requirement 为根,任务入档即索引;章节结构渲染(Obsidian 大纲可导航) |
| 开发任务流程 | **flow** | `.flow/` | 单次开发任务图(有向有环:NEXT 计划序 + BACK 执行后回连),用完可清 |

| skill | 面 |
|---|---|
| research | 调研工作流(gh 搜先例→沉淀为图,需求为根)+ 库 Cypher 操作(读写形/归档规约/四结构/边界坑) |
| flow | 任务流程(建图/按图执行/回连/收流程;plan mode 前置/spec 节点/TDD 循环/子代理委派)+ 库 Cypher 操作 |

节点是笔记、`[[wikilink]]` 是关系、Cypher 是查询语言;每库独立引擎态(单进程红线),库间零共享。

前提:本机装官方 relate(`irm https://relatedb.ai/install.ps1 | iex`)。深度文档 [relatedb.ai](https://relatedb.ai/docs/reference/cli/flags/)。
