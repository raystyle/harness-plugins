# dev — 开发流程进化插件

单 skill:evo 八相进化循环。需求驱动的全项目代码与文档换新:自省(理解需求后交叉分析对话历史意图 + git 代码修改历史)→ 按自省结论检索业界最优工具/库/代码/项目对标 → 差距对比 → 改进·扫描·测试·验收(图依赖,改一处对齐全部代码/测试/文档)→ 遥测(openobserve)回流。

## 依赖面

evo 不自带工具,依赖两个兄弟插件:

- 工具:`harness-call evo trace/graph/lint`(config 插件的 Rust 单二进制)+ git(事实线)
- 研究:gh-mcp 检索工具与 graph 知识图(context 插件);遥测:openobserve(context 插件)

## 触发时机

- 用户说"evo 一轮 / 进化这个项目 / 全换新"
- 重大需求落地后
- 周期性体系升级 / 遥测告警

流程细节见 [SKILL.md](skills/evo/SKILL.md)。
