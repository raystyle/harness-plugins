# dev — 开发流程进化插件

两个 skill,覆盖"怎么进化"与"怎么观测":

| skill | 用途 |
|---|---|
| evo | 七相进化循环:理解需求 → 自省两线交叉(对话历史意图 + git 修改历史)→ 对标业界最优 → 差距对比 → 图依赖换新(改进·扫描·测试·验收)|
| telemetry | 项目遥测接入与分析:OTel SDK 埋点 → OTLP 推 openobserve → schema-first 查询定位慢查询/错误率/性能基线 |

## 依赖面

evo 不自带工具,依赖两个兄弟插件:

- 工具:`harness-call evo trace/graph/lint`(config 插件的 Rust 单二进制)+ git(事实线)
- 研究:gh-mcp 检索工具与 graph 知识图(context 插件)
- 遥测:openobserve MCP(context 插件),埋点与查询指导见 telemetry skill

## 触发时机

- 用户说"evo 一轮 / 进化这个项目 / 全换新"
- 重大需求落地后
- 周期性体系升级 / 遥测告警

流程细节见 [SKILL.md](skills/evo/SKILL.md)。
