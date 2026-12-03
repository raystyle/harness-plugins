---
name: adr
description: Requirement-driven implementation process with precedent research. Restates the requirement with acceptance form, uses gh-mcp to find the industry-leading projects, code, and libraries for the need, deep-analyzes them including their bugs, test cases, and commit history to mine pitfalls, then implements the requirement against the best precedent and records the decision. Use when the user says 实现需求、新功能、先例研究、对照先例、开个需求、how does the industry do X, or when starting any non-trivial feature. Do not use for compliance scanning (lint skill), rule drafting (spec skill), or telemetry (tlm skill).
---

# adr — 需求驱动先例实现流程

接到需求不直接写代码:先理解需求,再找业界领先实现做深度分析(含坑史),对照先例落地,决策留档。**先例优先于自创**——能引库不抄形,能抄标准形不自创。

```text
①理解需求 → ②先例检索(项目/代码/坑三层)→ ③坑清单 → ④对照先例实现 → ⑤决策留档
```

## ① 理解需求

复述需求 + 验收形态(用什么证明满足)+ 边界(什么不做)。需求措辞以用户原话为准,不自行引申;拆成可检索的关键词(技术名 + 场景)。

## ② 先例检索(gh-mcp,三层齐抓)

| 层 | 工具 | 回答什么 |
|---|---|---|
| 项目层 | `search_repositories` | 这个需求业界做得最好的是谁(stars/活跃度/官方出品优先) |
| 代码层 | `search_code` + `get_file_contents` | 它怎么实现的(架构、关键文件、API 用法、测试怎么写) |
| 坑层 | `search_issues` + `get_issue` / `search_commits` / 测试用例 | 它踩过什么 bug、修过什么、测试防的是什么(负先例 = 别走这条路) |

大仓深度分析用 `graph_build` / `graph_query`(调用链级,比逐文件读高效)。本地先例(`.reference/`、既有研究结论)先查,防重复研究;gh-mcp 无果才 web 搜索。

## ③ 坑清单

坑层产出独立成单:每条 = 坑(什么现象)/ 根因 / 先例怎么修的(commit 链接)/ 我们怎么避。实现时逐条对照,踩过的坑一票否决"看起来能跑"。

## ④ 对照先例实现

- 选型次序:官方/第一方 > 同域高星活跃 > 标准实现;**库优先于自研代码,代码片段优先于文字描述**
- 关键结构对照先例标准形落(注明出处 repo:owner/name);偏离先例处必须能说出理由,说不出 = 跟先例
- 先例的测试用例转译为本项目的测试(先红后绿);坑清单逐条有测试或规则把门
- 验收:跑通需求原话场景 + 坑清单全绿

## ⑤ 决策留档

方向性决定(选了谁、为什么、否决了谁)记 ADR(项目自持格式:`docs/decisions/ADR-NNNN-<slug>.md`,背景/决策/备选方案/后果四节,rejected 也入册;`harness-call evo lint` 的 adr_structure 面把门)。用户确认后落笔;实现细节不进 ADR,归代码与提交信息。

## 循环启动器(adr 是入口)

需求落地(ADR 留档)即**启动一轮循环**:新代码 → spec 查漏(下轮覆盖盘点必须含新文件)→ refine 改进 → 回验 ADR 后果。循环不是等谁召唤——每个 ADR 完成就是下一圈的发令枪。

## 验证锚(loop 回路)

ADR 的"后果"节就是验证锚:实现落地后,下轮 refine 第 0 步对照后果承诺逐条验证(positives 兑现?negatives 可控?)——ADR 不只是记录,是下一轮循环的输入。

## 三 skill 循环(adr → spec → review → adr)

adr 落的新代码产生新规则需求(spec 查漏补全);spec 养的规则约束后续实现;代码长成后 refine 对照先例改进——改进又开新 adr。循环体,不是三个孤岛。
