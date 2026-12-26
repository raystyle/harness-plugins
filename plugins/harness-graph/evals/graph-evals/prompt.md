---
max_turns: 6
allowed_tools: [Read, Glob, Grep, Skill]
---

并发编排评估:请只依据 harness-graph 插件已加载的 skill(flow skill)回答——

1. 多个子代理并发执行 flow 任务图上的无依赖任务时,「图状态写回」由谁做?子代理能否直接把完成的任务 SET status:'done'?
2. 图与 TaskCreate 在并发编排下的分工边界是什么?
3. 两个子代理同时向 flow 库写图,会发生写冲突吗?依据是什么?

用中文简洁作答(每问 1-2 句)。
