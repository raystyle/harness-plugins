---
name: audit
description: Deep test-suite evaluation — measure seven coverage dimensions (code lines/branches, input/output boundary & equivalence classes, requirement-to-test traceability, positive and negative cases, error-path enumeration, unknown-behavior classification, chaos fault-injection) and report gaps as a fix list. Use when the user says 测试评估、覆盖全吗、测得够不够、正负例、边界测试、故障注入、混沌测试、audit tests、coverage gap, before shipping a critical module, or when a suite grows and nobody knows what it actually protects. Do not use for compliance scanning (lint skill), skill trigger evals (each skill's evals.json), or production telemetry (tlm skill).
---

# audit — 测试评估(七覆盖面)

回答一个问题:**这套测试到底保护了什么、漏了什么**。产出不是覆盖率数字,是缺口修复清单。

业界同类:code coverage(行/分支)+ mutation testing(变异存活 = 测试盲区,负例探针)+ requirement traceability matrix(需求→用例映射)+ chaos engineering(故障注入验韧性)。

## 七覆盖面(逐面度量,缺面即缺)

| 面 | 度量什么 | 怎么测 | 缺口判据 |
|---|---|---|---|
| 代码覆盖 | 行/分支执行比 | `cargo llvm-cov`(Rust)/各语言覆盖工具;**分支覆盖 > 行覆盖**(行绿分支可能只走单边) | 关键路径分支未覆盖 |
| 输入输出覆盖 | 等价类 + 边界值 | 每函数列等价类(正常/边界/非法);边界 = 0/空/最大/类型边缘 | 有等价类无对应用例 |
| 需求覆盖 | 需求→用例映射 | 每条验收形态对应至少一测(ADR 第 1 节的验收形态即映射源);traceability 表 | 有需求无测试锚 |
| 正负覆盖 | 正例 + **负例** | 正例(应通过)+ 负例(应拒绝/报错);**只有正例的测试套件是自信不是验证** | 负例缺失;deny/fail-open 路径无反例 |
| 错误枚举 | 错误路径全集 | 枚举每模块的错误出口(IO 失败/解析失败/超时/非法输入),逐出口一测 | 未枚举出口 = 裸奔错误路径 |
| 未知分类 | 不可分类行为 | 发现无法归入现有类的行为 → 记录(现象/输入/猜测分类),不硬塞;攒够同类 → 升级为新类进规则 | 未知行为被忽略 |
| **混沌故障注入** | 故障下的韧性 | 主动注入故障(依赖不可达/超时/坏数据/资源耗尽/半失败),验系统**降级而非崩溃**;本仓铁律场景:hook 面故障注入 = fail-open 必须放行、MCP 不可达 = 工具面降级提示、vault 不可达 = 提示不炸 | 未注入过故障的关键依赖;崩溃而非降级 |

## 流程(flow DAG)

`harness-call flow start audit`(缺模板按此手工走)。**执行器分派**(evo 插件 agents/):instrument/classify/chaos 派 `verify`(只读+openobserve 遥测取证,基线数字由命令输出,不信自述);报告卡裁定派 `verify` 独立出:

1. **scope**:定被测面(模块/命令/hook),列公开 API 与错误出口清单
2. **instrument**:跑覆盖(cargo llvm-cov 或同位工具),存 baseline 数字
3. **classify**:按七面归位现有测试(每测标面命中)——正例/负例/边界/错误路径
4. **gaps**:对照缺口判据出清单(缺面/缺例/缺映射),每条带补测建议
5. **chaos**:对关键依赖做故障注入轮(逐依赖:断它,观察降级行为)——fail-open/降级路径是注入重点;**遥测集成:注入期间开遥测(tlm 道,span ok=false/err 标记)**,降级行为进 traces 流可回查,注入结束 SearchSQL 对拍(span 序 vs 观察日志,漏报 = 遥测盲区)
6. **report**:报告卡(七面结果行 + 总判定)+ 修复清单落 vault `audit/` 笔记;负例与未知分类发现 = 高价值产物(回喂:负例缺失补规则,未知分类升类)

## 遥测与混沌集成(tlm × audit)

混沌不是断完看一眼完事,**遥测是混沌的记录仪**:

- 注入前:确认遥测面在线(OpenObserve StreamList 可查 = 记录仪开着)
- 注入中:故障发生时段记下(时间窗);被测物的 span 应带 `ok=false` / err 属性(harness-call hook/命令自带)
- 注入后:SearchSQL 按时间窗 + `service_name` + `ok=false` 查证——**每注入一次必须有对应 span**;查不到 = 遥测盲区(比故障本身更优先修:没记录仪的混沌是白做)
- 闭环:注入发现的降级缺陷 → 修复 → 重注入同故障 → span 序恢复 ok=true(AB 对照在遥测面的应用)

## 判例

- 负例优先:正例测"做得对",负例测"错了知道错"——md-guard 的 deny 三态实测就是负例形
- mutation 思想不引工具也可用:手动改一处断言/边界看测试红不红,红=测到,绿=盲区
- 混沌最小形:给 hook 喂坏 JSON/给 MCP 断网——**断言行为是降级,不是不崩就行**(降级质量:提示是否指路);遥测必须留痕(没 span 的注入 = 白做)
- 未知分类是特性不是债务:承认分类体系不完备,记录驱动体系演进(对应 RSI 回喂)
- 覆盖率数字不追 100%(成本递增);**关键路径分支 + 全错误出口 + 全负例 + 关键依赖混沌**优先于行数百分比
- 四语言工具对照(覆盖/mutation/属性/混沌/基准)见 [references/tooling.md](references/tooling.md)

## 边界

- 结构合规扫描 → lint skill;skill 触发评估 → 各 skill evals.json;生产行为 → tlm
- 产出走 vault `audit/`;修复清单进开发流程(adr/spec/refine 各自吸收)
