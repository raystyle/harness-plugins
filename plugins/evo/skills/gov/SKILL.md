---
name: gov
description: Govern a project by the current plugin shape — inventory the repo's local hooks, tools, skills, and rules that overlap with the harness-plugins surface (session archive, intent trace, graph/lint, ADR, telemetry), migrate them to the plugin implementations (harness-call commands + plugin-registered hooks), verify parity with baseline runs, ablate the superseded local code, and rewrite docs to point at plugin commands. Use when the user says 消融、去重、统一插件体系、治理这个项目、按插件形态整改、治理 hook/文档/结构、gov、govern、clean the repo's tooling, or when a repo still runs its own intent-trace / system-lint / system-graph / archive-session / guard scripts the plugins already provide. Do not use for repo-specific gates with no plugin equivalent (those stay) or new-feature work (adr skill).
---

# gov — 按插件形态治理项目(governance 缩写)

目标仓自建的 Claude Code 体系工具与 harness-plugins 插件面重合的部分,消融迁移到插件实现——单一实现多仓复用;仓专属门保留,只去重不拆功能。

业界同类:Governance / Tooling Audit / Repo Hygiene——工具单一真源原则的收敛实践。

## 重合对照表(先盘点后动手)

| 本地实现(典型) | 插件面 | 迁移判定 |
|---|---|---|
| `tools/intent-trace.*` 意图轨迹 | `harness-call trace <session.jsonl>` | 消融(四组数一致) |
| `tools/system-graph.*` 依赖图 | `harness-call graph [health\|deps <路径>]` | 消融:机制同,边表按仓重种 `.claude/evo.json`(进 git) |
| `tools/system-lint.*` 体系检查 | `harness-call lint`(六面:内置 relations 十五类 + alint 外部门) | **按查拆分**:插件已覆盖的消融;仓专属检查平移为声明式 relations,不养本地 mjs |
| `hooks/archive-session` + 补漏脚本 | config 插件 session-archive hook(plugin.json 注册)+ `harness-call hook session-archive` 手动补漏 | 消融:settings 删本地注册 |
| `hooks/guard-dangerous` 危险命令拦截 | Claude Code 原生 `permissions.deny`(settings.json) | 消融:模式转 deny 列表,零 hook 零 node |
| `hooks/verify-evidence` / `adr-trigger` 提醒类 | 插件 skill 的 description 触发面(adr/spec/lint) | 消融:提醒语义弱,触发面已覆盖 |
| 本地 statusline 脚本 | config 插件 harness-call 渲染(setup 接线) | 消融 |
| 术语/受控词表(mjs 内硬编码) | .claude/evo.json `term_rules`(声明式,规则即数据) | 平移 |

## 循环启动(两级发令)

- **adr 启动**(内圈):需求落地即转——新代码触发 spec 查漏,常态运转
- **gov 启动**(外圈):治理消融铺路后,目标项目首次接入循环——`gov` 消融统一插件体系,落地后的第一轮 spec 覆盖盘点 = 循环点火;此后由 adr 常态驱动

## 流程(五步,每步有证据)

1. **盘点**:`ls tools/ .claude/hooks/` + settings.json hooks/permissions 段 + skills 目录,逐个对照上表;输出保留/迁移/存疑三档清单,存疑问用户
2. **基线**:迁移前本地实现真跑留证(各 lint 退出码、graph STALE 数、trace 四组数)——对拍依据
3. **接线**:确认 `harness-call` 在 PATH(config 插件 ≥0.3.10,过期先 `cargo build --release` 重部署);种 `.claude/evo.json`——边表从本地 system-graph 平移、relations 对照 harness-plugins 仓形;`lint` 红属预期(规则未种全)
4. **对拍**:插件跑同输入与第 2 步基线比对——**结构性指标为准**(文件数/事件数必一致);prompt 口径差异记判例不阻迁移(各实现噪声过滤器不同);不一致 = 插件 bug 优先修插件(spec 流程),不回退
5. **消融**:删本地重合实现(代码+测试+hooks 注册);git 一次提交记迁移;`CLAUDE.md`/`.claude/README.md`/skills 同轮改指插件命令;justfile/makefile 的 lint/graph recipe 改指 `harness-call lint`/`graph`

## 对拍基准指标(结构对拍)

- trace:文件数/事件数精确一致(本仓两役实证:pve-mcp 445=445、herdr-ccoe 76/273)
- lint:插件发现集合**不劣化**——本地报的插件必须也能报(允许插件报更多:规则面更宽)
- graph:边覆盖不缩水(平移边数一致)

## 战役判例(实弹积累)

- **对拍是插件质量第二数据源**:首役(herdr-ccoe,42cb8f1)抓 memory CR 假阳性;二役(pve-mcp,5087697)抓非 assistant 行混入 18 条重复事件、INDEX 四列形、短 id 孤儿——每消融一个仓,插件被真实语料压一遍
- **INDEX 双形**:两列(日期|session)与四列(短id|日期|原因|文件)都存在;短 id 是前 8 位,孤儿匹配须前缀
- **旧仓可能没有 INDEX**(旧版 hook):session-archive 接管后自动建,先手补
- **本机态 vs 克隆态**:凡依赖 gitignore 实体的对账,无实体环境(CI)只提示不阻门

## 三面治理(hook / 文档 / 结构)

- **hook**:注册面查 plugin.json hooks(四形齐全);危险命令防线 = settings.json permissions.deny;`hooksline.rs` 渲染面有 lint 门。发现新 hook 需求先问:能否用原生 permissions/skill 触发面替代
- **文档**:README ≤ 官方形(≈105 行,入口导航);CHANGELOG 由 `harness-call release` 统一插行;导航词面(doc_gates_echo)与实现同步;md 链接/黑话/版本记载由 relations 门把守
- **结构**:`.rumdl_cache/` 等缓存目录进 gitignore;杂文件(无归属根文件)零容忍;`.claude/rules/` paths 域 rule 治理散纪律

## 流程控制(harness-call flow)

本 skill 是 loop 型任务,开轮即受 DAG 门:`harness-call flow start gov` → 五步各 `flow done <run> <步名>`(inventory/baseline/wire/parity/ablate)→ 全绿收轮。消融未过 parity 不许进 ablate(deps 门),治理再大也不跳步。模板在 `.claude/evo.json` flows.gov。

**执行器分派**(evo 插件 agents/):inventory/baseline 派 `verify`(只读盘点+跑基线命令取证);wire 大块接线派 `impl`(worktree);parity 对拍派 `verify`(A/B 数字由命令出,作者回报 = untrusted);ablate 删代码可派 `impl`。

## 边界

- 仓专属门(无插件等价物)保留——这是设计不是遗漏;值得声明化的转 relations,不值的不动
- 迁移后新机零自建:装插件 + setup 即全套,这是消融的验收形态
- 降级纪律:插件工具确实坏时才用直查/脚本,降级写明正道与原因(「自己的工具自己走」判例)
