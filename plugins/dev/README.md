# dev — 开发流程进化插件

单 skill:evo 八相进化循环。需求驱动的全项目代码与文档换新:自省(ctxs + sessions)→ gh-mcp 检索先例 → 对比差距 → 改进·扫描·测试·验收(图依赖,改一处对齐全部代码/测试/文档)→ 遥测(openobserve)回流。

## 依赖面

evo 不自带工具,依赖两个兄弟插件:

- 工具:`harness-call evo trace/graph/lint`(config 插件的 Rust 单二进制)
- 研究:gh-mcp 检索七工具(context 插件);遥测:openobserve(context 插件)

## 触发时机

- 用户说"evo 一轮 / 进化这个项目 / 全换新"
- 重大需求落地后
- 周期性体系升级 / 遥测告警

流程细节见 [SKILL.md](skills/evo/SKILL.md)。
