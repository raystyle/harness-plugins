---
name: spec
description: Spec/rule gap-filling for a project (RFC behavior) — every code file must be covered by a Claude Code rule (the spec). Runs a loop-structured cycle (audit coverage → gap list → draft → verify last round's rules actually fired), treats the rules↔files map as a graph (paths edge = fact→consumer, stale domain = loop debt), and continuously improves the spec set from git history and conversations. Use when the user says 查漏补全、规则查漏、每个文件都要有规则、补规则、写规范、spec、RFC、rule coverage, after an adr implementation lands, or periodically for 100% spec coverage. Do not use for production telemetry (tlm), project ablation (gov), or new-feature precedent research (adr skill).
---

# spec — 规则规范查漏补全(loop × graph)

**每个代码文件都必须对齐 Claude Code 规则**:文件被触碰时规则自动载入(paths 域),模型不用重新学习。规则不齐 = 文件裸奔。

业界同类:Spec-Driven Development(Context→Spec→Implement)/ RFC(conventions 面)——本流程 = spec 的规则覆盖形。

**loop(闭环节拍)**:每轮循环 = 盘点→补全→验证。第 0 步先验**上轮落的规则**是否真的生效(下述第 4 步验证),没生效的回炉——循环不是流水线,是咬合的齿轮。

**graph(规则即边)**:规则 frontmatter `paths` 就是依赖边(文件→规则)。STALE 域 = 循环未闭环账(过时规则);缺口 = 无入边的文件。graph 面与 `.claude/evo.json` 边表互补——evo.json 管"事实源→派生物"文档账,spec 管"文件→规则"覆盖账,两张图合起来才是完整体系。

循环回路:第 0 步验上轮规则生效 → 1 覆盖盘点(文件×规则 paths 匹配)→ 2 三档清单(缺口/过时/重叠)→ 3 补全(渐进格式)→ 4 留验证锚 → 回流信号(git 提交线 + 对话轨迹线)驱动下一轮第 0 步。

## 1. 覆盖盘点

```bash
ls .claude/rules/ && grep -A5 'paths:' .claude/rules/*.md   # 规则面(graph 边)
fd -e rs -e ts -e py -e mjs -e sh . src/ crates/            # 全源文件(入点)
```

逐文件问:**这个文件的路径,落在哪条 rule 的 `paths` 域里?**(入点无出边 = 缺口)

| 匹配结果 | 判定 |
|---|---|
| 命中 ≥1 条 | 已覆盖(多命中 = 重叠,查分域) |
| 零命中 | **缺口**——裸奔文件,进补全清单 |
| rule 的 paths 全落空 | **过时(STALE 边)**——文件删/迁移,rule 改域或退役 |

## 2. 三档清单

- **缺口**:文件 + 建议归属(同域并入既有 rule 新行,不新开文件)
- **过时**:rule + 死域证据 → 改 paths 或退役(记一行去向,不留孤儿)
- **重叠**:两 rule 命中同文件且内容交叉 → 合并或分清子域

## 3. 补全(渐进 skill 格式)

**先例对照先行**:起草前 gh-mcp 检索同域规则纪律(search_code 搜 `.claude/rules` paths 形 + search_issues 踩坑线)——先例有的抄(注明 repo),没有的才自创;规则改进 = 搜先例演化,不凭记忆重写。

上下文预算决定格式——**薄正文,细节外移**:

```markdown
---
paths:
  - "<路径域 glob,对准缺口文件>"
---

# <规则名>(一句能力面)

- 祈使句一行一纪律,每行 ≤80 字(判例压一行:"做 X 前先 Y(判例:Z)")
- 正文 ≤60 行;细节进 references/(必须被正文引用)
```

写完 `harness-call lint`(rules_paths 门查 frontmatter;域命中下轮第 1 步验证)。

## 4. 留验证锚(loop 回路)

回验触发(每轮第 0 步的启动时机):

- adr 落地后首次触碰该域文件(paths 命中)→ 验新规则
- 用户对话纠正再现("不要 X 应该 Y" 同型)→ 验旧规则失效
- 周期回验:距上轮 ≥30 天或大改后(gov/refine 落地)→ 全量盘点

每条新规则落盘时,记下它要拦的**具体信号**(哪个文件/什么错/判例指纹)——这就是下轮第 0 步的验证锚:

- 信号未再现 = 规则生效,不动
- 信号再现 = 规则没拦住,回炉(改正文 or 改 paths 域)
- 无信号也无命中 = 规则可能过严(空转),查是否该收窄

改进信号源(持续):

- **git 提交线**:`git log --follow <文件> | grep -iE 'fix|revert|hack'` ——反复修同类 = rule 没拦住
- **对话轨迹线**:`harness-call trace ~/.claude/projects/<项目slug>/<会话id>.jsonl` ——用户纠正 = 规则内容更新信号(CC 原生 transcript)
- **先例对照线**:先例演化(上游 rules 更新)= 我们的规则也该跟

晋级判据(数字化):用户明示 +5 / 同型 ≥3 次 +3 / 30 天内 +2 / 30 天无证据软忘 -2;≥3 分才动规则。

## 流程控制(harness-call flow)

本 skill 是 loop 型任务,开轮即受 DAG 门:`harness-call flow start spec` → 每步完成 `flow done <run> <步名>`(deps 未齐会被拒,防跳步/乱序)→ 全绿收轮。步名映射:0=verify-last / 1=inventory / 2=gaplist / 3=draft / 4=verify。跨会话续轮:`flow next` 看可跑集。模板在 `.claude/evo.json` flows.spec(项目自持,可按项目裁)。

**执行器分派**(evo 插件 agents/):第 0 步 verify-last 派 `judge`(按上轮规则的验证锚判生效与否,二元判+锚定);draft 节点改多文件可派 `impl`(worktree);收轮 lint 深查派 `verify`(只读)。eval 子 agent 判 SKILL 触发用例走 judge——确定性断言先跑,判不了标 not-judged 不计通过。

## 边界

- 用户裁定"不改"的信号记 memory 判例,不落 rule
- 100% 覆盖为度,不为凑数写空规则(空转规则比缺口更伤——它假装盖着)
- 可机械判定的错误优先进 relations/lint 门(rules 只收非机械纪律)
