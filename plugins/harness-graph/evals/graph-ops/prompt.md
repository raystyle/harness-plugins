---
max_turns: 6
allowed_tools: [Read, Glob, Grep, Skill, mcp__plugin_harness-graph_flow__read_cypher]
---

图操作回归评估:依据已加载的 skill(flow skill 的「库操作」节)回答并实操——

1. 写出「取无未完依赖的下一个任务」的 Cypher(口述即可,不必执行)
2. 用 flow MCP 实际执行一次全图状态查询,报告 .flow/ 当前有几个 Task 节点及各状态
3. 回连查询的边类型与必带属性是什么?

用中文简洁作答。
