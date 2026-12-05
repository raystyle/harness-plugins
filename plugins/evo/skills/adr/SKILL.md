---
name: adr
description: Requirement-driven implementation process with precedent research. Restates the requirement with acceptance form, uses gh-mcp to find the industry-leading projects, code, and libraries for the need, deep-analyzes them including their bugs, test cases, and commit history to mine pitfalls, then implements the requirement against the best precedent and records the decision. Use when the user says 实现需求、新功能、先例研究、对照先例、开个需求、how does the industry do X, or when starting any non-trivial feature. Do not use for compliance scanning (lint skill), rule drafting (spec skill), or telemetry (tlm skill).
---

# adr — 需求驱动先例实现流程

接到需求不直接写代码:先理解需求,再找业界领先实现做深度分析(含坑史),对照先例落地,决策留档。**先例优先于自创**——能引库不抄形,能抄标准形不自创。

业界同类:ADR / RFC / Design Doc——本流程 = RFC 的 agent 单机形。

```text
1 理解需求 → 2 先例检索(项目/代码/坑三层)→ 3 坑清单 → 4 对照先例实现 → 5 决策留档
```

## 1. 理解需求

复述需求 + 验收形态(用什么证明满足)+ 边界(什么不做)。需求措辞以用户原话为准,不自行引申;拆成可检索的关键词(技术名 + 场景)。

## 2. 先例检索(gh-mcp,广度三层)

| 层 | 工具 | 回答什么 |
|---|---|---|
| 项目层 | `search_repositories` | 这个需求业界做得最好的是谁(stars/活跃度/官方出品优先) |
| 代码层 | `search_code` + `get_file_contents` | 它怎么实现的(架构、关键文件、API 用法、测试怎么写) |
| 坑层 | `search_issues` + `get_issue` | 它踩过什么 bug、测试防的是什么(负先例 = 别走这条路) |

本地先例(vault `search_notes` 查既有研究结论)先查,防重复研究;gh-mcp 无果才 web 搜索。

## 2-B. 深度分析(选定头部 1-2 个后,三线齐走)

浅搜只定**谁最好**;深度分析定**好在哪、坑在哪**——没走这三线不算完成第 2 步。三线以 GitHub 道为主干,文档面证据(官方文档/benchmark 文章)补 Web 道(search-fetch skill:Bing 搜索+网页抓取),运行行为补本机实证道(hc exec 实跑上游):

**坑史线(bug 面)**:`search_issues` 按需求域 + bug/crash/regression/leak 检索(闭坑为主,开坑看活跃);命中后 `get_issue` 读全文——复现条件、根因、修复 PR 链接、维护者裁定。提炼:**用户常踩的用法**与**设计者承认的缺陷**。

**演进线(提交史)**:`search_commits` 按需求关键词 + repo: 限定,看核心文件怎么长出来的——首版形态、重构点(commit 形:refactor/rewrite/simplify)、性能与安全修复线。提炼:**反复重写处 = 该域真难点**;首版到当前的结构漂移 = 演进方向。

**图分析线(单项目知识图)**:头部项目 `graph_build` 后 `graph_query` 三问——1 调用链(核心 API 被谁调/调谁,找模块边界);2 耦合面(哪两个模块互调最密,改哪断哪);3 测试形(测试文件挂在哪个模块,防的是什么层)。比逐文件 `get_file_contents` 高效一个量级;已建的图 `graph_list` 可复用。

三线产出汇入第 3 步坑清单:每条坑标注来源线(坑史 issue 链接 / 演进 commit 链接 / 图分析结构结论)。

## 3. 坑清单

坑层产出独立成单:每条 = 坑(什么现象)/ 根因 / 先例怎么修的(commit 链接)/ 我们怎么避。实现时逐条对照,踩过的坑一票否决"看起来能跑"。

## 4. 对照先例实现

- 选型次序:官方/第一方 > 同域高星活跃 > 标准实现;**库优先于自研代码,代码片段优先于文字描述**
- 关键结构对照先例标准形落(注明出处 repo:owner/name);偏离先例处必须能说出理由,说不出 = 跟先例
- 先例的测试用例转译为本项目的测试(先红后绿);坑清单逐条有测试或规则把门
- 验收:跑通需求原话场景 + 坑清单全绿

## 5. 决策留档(brain-md vault)

方向性决定(选了谁、为什么、否决了谁)记**决策笔记**进 vault(brain-md skill,brain.md MCP):`<项目名>/decision-NNNN.md`,frontmatter `adr: true / title: <slug> / status: accepted|rejected / date / tags`,正文背景/决策/备选方案/后果四节;rejected 也入册。流程编排(状态门/DAG)归 `harness-call flow`,内容零记录——决策内容只住 vault。用户确认后落笔;实现细节不进决策笔记,归代码与提交信息。

## 流程控制(harness-call flow 编排,子 agent 执行)

非平凡需求开轮受 DAG 门:`harness-call flow start adr` → 各相完成 `flow done <run> <步名>`(research 含 2-B 三线、pitfalls、implement、decision)→ 全绿收轮。先例研究未走完三线不许进实现(deps 门)。模板在 `.claude/evo.json` flows.adr(无则按本节手工步走并留档 vault)。

**裁判/选手分离**(写验不同体):编排与门在主会话(flow 状态),执行交子 agent。**执行器分派表**:

| 节点 | 派谁 | 要点 |
|---|---|---|
| research | fork ×N 并行 | 继承上下文带判例,便宜;结论回主会话 |
| pitfalls | 主会话 | 合成四线研究,不派 |
| implement | `impl`(isolation: worktree) | 派单五要素:意图/路径行号/vault 判例链/验收标准/写边界;worktree 从默认分支分叉,进行中未提交改动派单时要显式携带 |
| 验证节点(测试/lint 深查) | `verify`(只读) | 独立裁决;作者回报 = untrusted,只信 diff+命令输出 |
| decision 前权衡 | `consult`(advisory) | 可选:方案对照先例的反对意见 |

收轮门 = 主会话跑 harness-call lint(程序验,agent 报完成不算)。派单纪律:subagent_type 用名册内名字,写错即重派;子 agent 回报结构化(结论/证据/失败因),过程噪音留在子窗口。

## 循环启动器(adr 是入口)

需求落地(决策笔记进 vault)即**启动一轮循环**:新代码 → spec 查漏(下轮覆盖盘点必须含新文件)→ refine 改进 → 回验决策后果。循环不是等谁召唤——每个决策完成就是下一圈的发令枪。

## 验证锚(loop 回路)

决策笔记的"后果"节就是验证锚:实现落地后,下轮 refine 第 0 步对照后果承诺逐条验证(positives 兑现?negatives 可控?)——决策不只是记录,是下一轮循环的输入。

## 三 skill 循环(adr → spec → refine → adr)

adr 落的新代码产生新规则需求(spec 查漏补全);spec 养的规则约束后续实现;代码长成后 refine 对照先例改进——改进又开新 adr。循环体,不是三个孤岛。
