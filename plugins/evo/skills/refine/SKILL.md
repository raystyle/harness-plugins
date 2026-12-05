---
name: refine
description: Review existing project code against industry precedents. Surveys what the project has (git history + current implementation), searches the industry-leading precedents for each weakness, analyzes their strengths and our gaps, then improves the code — every finding is a review verdict with data fingerprints. Use when the user says 审查、review 一下、复盘存量、对照先例改进、看看业界怎么做、code review、自省改进, for periodic system reviews after major changes land. Do not use for new-feature work (adr skill), rule drafting (spec skill), or compliance scanning (lint).
---

# review — 存量代码审查与先例改进

与 adr 同一流程骨架,起点相反:adr 从**需求**出发找先例实现,refine 从**已有代码**出发找差距。不新增功能,专做"现状盘点 → 业界对照 → 改进落地"。

业界同类:Refactoring / Tech-debt reduction——本流程 = refactoring 的先例对照形。

```text
1 存量盘点(改过什么/现有结构)→ 2 自省信号(错误与病灶)→ 3 先例对照(业界领先的长处与我们的不足)
→ 4 差距清单(吸收/改进/自创)→ 5 改进落地 + 验证
```

## 1. 存量盘点

- **意图线**:`harness-call trace ~/.claude/projects/<项目slug>/<会话id>.jsonl`(每文件为什么改;CC 原生 transcript)
- **事实线**:`git log --oneline --follow <热点文件>`(改了几轮、反复修补处 = 结构问题信号)
- **结构面**:现有目录/模块/接口盘点,画出"现在是什么样"

## 2. 自省信号(只挑值得改的)

同文件反复修补 ≥3 次 / 用户纠正原话 / 中断集群——这些是**病灶**,不是噪声;健康面不进改进清单。信号归纳为具体命题:"X 处的 Y 机制设计不好",而不是"代码很乱"。

## 3. 先例对照(gh-mcp)

对每个命题找**业界领先的对应物**,长处与不足双向分析:

| 层 | 工具 | 回答什么 |
|---|---|---|
| 项目层 | `search_repositories` | 这块业界做得最好的是谁 |
| 实现层 | `search_code` + `get_file_contents` | 它这块怎么写(长处);读它的 issue/CHANGELOG 找它的不足 |
| 演进层 | `search_commits` / `search_pull_requests` | 它从我们的形态改到今天的路径(我们缺的中间步) |

深度分析用 `graph_build` / `graph_query`。**长处要能落地为具体改法,不足要能说明为什么我们不该抄**——两头都说不清的先例是装饰品。

## 4. 差距清单(三档裁定)

| 差距 | 动作 |
|---|---|
| 业界成熟方案,我们没有 | **吸收**(引依赖/抄标准形,注明出处) |
| 我们有但落后先例 | **改进**(对照补齐) |
| 先例也不解决 | 自创(决策笔记进 vault 说明为什么) |

清单落 memory 或 issue;改进前用 `harness-call graph deps <路径>` 反查连带面(代码/测试/文档同轮对齐)。

## 5. 改进落地 + 验证

- 逐条实施:换新不护旧(旧兼容壳/死代码/过时注释同轮清除)
- 验证四绿:`harness-call lint` / `alint check` / 测试(先红后绿)/ `evo graph` STALE=0
- 实跑核心路径记耗时/输出,对比改进前基线——**没有基线对比的"变好了"不算改进**

## 验证锚(loop 回路)

改进落盘时记**基线对比数据**(改进前耗时/行为),下轮 refine 第 0 步先对照——基线变好才兑现金;没变好 = 改进失败,回炉。evo(spec)的规则验证锚与 refine 的基线锚同构:两个 loop 共用一个回验节拍。

## 边界

- 新功能走 adr skill(从需求出发);refine 只碰已有代码
- 病灶没有先例可对照时,自创方案记决策笔记(vault),不留"待定"
- 大改拆轮:一轮一个主题(如"遥测面"/"工具面"分轮),不混锅

## 流程控制(harness-call flow)

本 skill 是 loop 型任务,开轮即受 DAG 门:`harness-call flow start refine` → 五步各 `flow done <run> <步名>`(survey/precedent/gaps/rework/baseline)→ 全绿收轮。第 0 步基线回验并入 survey(盘点同时取旧基线对照)。模板在 `.claude/evo.json` flows.refine。

**执行器分派**(evo 插件 agents/):precedent 派 fork ×N 并行研究(继承上下文);rework 大块改动派 `impl`(isolation: worktree,派单带五要素);baseline/收轮深查派 `verify`(只读,基线数字由命令输出取证,不信自述)。

## 三 skill 循环(adr → spec → refine → adr)

refine 改进产出的新形态代码由 spec 补规则;改进中的方向性决定落 vault 决策笔记;先例差距的吸收实现即 adr 的新需求。循环体,不是三个孤岛。
