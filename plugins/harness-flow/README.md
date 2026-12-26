# harness-flow — 开发任务流程

`.flow/` = 单次开发任务图(relate markdown 库,用完可整目录清):**有向有环**——`NEXT` 边是计划序,`BACK` 边是执行后回连(带 why);Task 工具(TaskCreate/TaskUpdate)驱动执行,flow MCP 存图真相。

| 面 | 内容 |
|---|---|
| MCP(harness-flow) | `relate serve --database <项目>/.flow --snapshot-format markdown --mcp stdio`(stdio 挂本会话) |
| skill(flow) | 工作流四步:建图(并行种子化)→按图执行(双写)→回连(BACK+why)→收流程(复盘查询) |

前提:本机装官方 relate;Task 工具需 settings.json env `CLAUDE_CODE_ENABLE_TASKS=1`。研究文档库在 [harness-research](../harness-research/README.md)。
