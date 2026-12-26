---
max_turns: 6
allowed_tools: [Read, Glob, Grep, Skill]
---

research 编排评估:只依据已加载的 skill(research skill)回答——

1. 一个新调研需求进来,默认执行路径是什么?(谁做哪步,子代理在哪个环节默认介入)
2. 多个 researcher 子代理并发跑时,哪个节点不允许并发改?为什么?
3. 主会话在什么时机做「验收」?

用中文简洁作答(每问 1-2 句)。
