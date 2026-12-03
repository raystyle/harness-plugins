---
name: spec
description: Spec/rule gap-filling for a project (RFC behavior) — every code file must be covered by a Claude Code rule (the spec). Scans each file's paths domain against .claude/rules/ for uncovered files or stale specs, drafts rules like RFCs (search precedents first, cite sources, progressive skill format), and continuously revises the spec set from git history and conversations. Use when the user says 查漏补全、规则查漏、每个文件都要有规则、补规则、写规范、spec、RFC、rule coverage, after an adr implementation lands, or periodically for 100% spec coverage. Do not use for production telemetry (tlm), project ablation (gov), or new-feature precedent research (adr skill).
---

# spec — 规则规范查漏补全与持续改进(spec/RFC 行为)

**每个代码文件都必须对齐 Claude Code 规则**:文件被触碰时规则自动载入(paths 域),模型不用重新学习。规则不齐 = 文件裸奔。上下文贵,所以 rule 用 skill 的渐进方式写(正文薄,细节外移),持续从历史提交与对话中补全。

```text
①覆盖盘点(每文件×每规则 paths 匹配)→ ②缺口与过时清单
→ ③补全(渐进格式)→ ④持续改进(历史提交 + 对话轨迹驱动)
```

## ① 覆盖盘点

```bash
ls .claude/rules/ && grep -A5 'paths:' .claude/rules/*.md   # 现有规则面
fd -e rs -e ts -e py -e mjs -e sh . src/ crates/            # 全部源文件
```

逐文件问:**这个文件的路径,落在哪条 rule 的 `paths` 域里?**

| 匹配结果 | 判定 |
|---|---|
| 命中 ≥1 条 | 已覆盖(多命中 = 规则重叠,查分域是否清晰) |
| 零命中 | **缺口**——裸奔文件,进补全清单 |
| rule 的 paths 全部落空(域内无文件) | **过时**——文件被删/迁移,rule 该跟着改域或退役 |

工具把门:`harness-call lint` 的 `rules_paths` 查 frontmatter 形;覆盖匹配靠本步路径对照。

## ② 缺口与过时清单

产出三档:

- **缺口**:文件 + 建议归属(并入既有 rule 还是新开)——同域规则优先并入新行,不新开文件
- **过时**:rule + 死域证据 → 改 paths 或退役(退役记一行去向,不留孤儿 rule)
- **重叠**:两条 rule 命中同一文件且内容交叉 → 合并或分清子域

## ③ 补全(渐进 skill 格式)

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

### 先例对照(写规则前必走)

为代码写规则不是闭门造:先搜**业界对这块代码怎么立规矩**,再落笔——

- **gh-mcp 两线**:①实现线(`search_code`:同域项目怎么写 contributing/rules/CLAUDE.md 的对应纪律)②踩坑线(`search_issues`:该域反复出的问题 = 规则该拦什么)
- 对照产出两条:先例有的纪律**抄进正文**(注明出处 repo);先例都没管的、我们踩过坑的,才是自创条款
- 规则改进同样适用:改规则 = 搜"别人这条规则怎么演化"(先例版本对比),不凭记忆重写

写完跑 `harness-call lint`(rules_paths 面把门 frontmatter;paths 域命中由下轮①验证)。

## ④ 持续改进(历史提交 + 对话 + 先例三线驱动)

规则不是一次写全——**从轨迹里长出来**:

- **git 提交线**:`git log --follow <文件> | grep -iE 'fix|revert|hack'` ——反复修同一类问题 = 该文件的 rule 没拦住,回炉(改正文或改 paths)
- **对话轨迹线**:`harness-call trace .claude/sessions/<id>.jsonl` ——用户纠正("不要 X 应该 Y")= 规则内容更新信号;同文件同意图编辑 ≥3 次 = 规则缺失或写得不够拦
- **先例对照线**:规则落笔时搜过先例的,记录出处;先例演化(上游 rules 更新)= 我们的规则也该跟——不追先例的规则会过期
- **晋级判据**(数字化防即兴):用户明示 +5 / 同型 ≥3 次 +3 / 30 天内 +2 / 30 天无证据软忘 -2;≥3 分才动规则,单次噪声不碰

改规则的纪律:改前 `ls .claude/rules/` 看是否该并入;改后 lint;下轮自省对照"信号不再现"。

## 边界

- 用户明确裁定"不改"的信号,记 memory 判例,不落 rule
- 规则密度以覆盖为度:100% 文件有域,不为凑数写空规则
- 可机械判定的错误优先进 relations/lint 门(rules 只收非机械纪律)

## 三 skill 循环(adr → spec → review → adr)

spec 养的规则约束 adr 实现;reflect 发现的先例差距回灌规则改进;规则的 paths 域随 reflect 的重构调整。规则体系是循环的燃料与产物。
