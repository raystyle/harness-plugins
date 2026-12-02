---
name: evo
description: Intent-trace driven rule formation for a project. Analyzes each code file's modification intent and errors from session history (harness-call evo trace), cross-checks every recurring pattern against the project's .claude/rules/ to find uncovered ones, alerts on missing rules, and writes new rules in the fixed progressive format so they load as path-scoped skills. Use when the user says 意图分析、自省、规则扫描、缺规则、补规则、rule 养成、intent trace, after a work session wraps up, or when the same mistake appears twice. Do not use for production telemetry analysis (openobserve skill) or for writing project code itself.
---

# evo — 意图轨迹分析与规则养成

会话数据是规则的原料:每个代码文件**为什么改、改错了什么**,沉淀成一条规则,下次同类文件自动载入(rule 即路径域 skill:frontmatter `paths` 命中即加载,零调用成本)。

```text
①意图轨迹(改了什么、为何改、错在哪)→ ②规则覆盖扫描(有无对应 rule)
→ ③缺规则告警 → ④规则养成(固定格式)
```

## ① 意图轨迹(intent trace)

```bash
harness-call evo trace .claude/sessions/<id>.jsonl --limit 10   # 四组数 + 每文件意图时间线
git log --oneline --follow <热点文件>                            # 事实线:改了几轮、每轮解决什么
```

对轨迹中每个文件提取两类信号:

| 信号 | 数据特征 | 含义 |
|---|---|---|
| 意图 | 驱动 prompt + thinking | 这个文件为什么改 |
| 错误 | 同文件同意图编辑 ≥3 次 / 用户纠正("不要 X 应该 Y")/ 中断集群 | 第一次(或第二次)没做对 |

## ② 规则覆盖扫描

对每个**错误信号**(意图信号不改代码,只有错误信号养规则)问一句:

> `.claude/rules/` 里有没有一条 rule,其 `paths` 覆盖这个文件、正文恰好拦住这个错?

扫描法:列 `ls .claude/rules/` → 逐条看 frontmatter `paths` 是否命中热点文件路径 → 命中的看正文是否覆盖该错误模式。`harness-call evo lint` 的 `rules_paths` 检查 frontmatter 完整性,覆盖匹配靠本步判断。

## ③ 缺规则告警

无对应 rule 的错误信号 → 告警清单(文件 / 错误模式 / 建议 rule 的 paths 域)。

**数字化晋级判据**(防即兴;clean-chrome self-reflection 先例):

| 证据 | 权重 |
|---|---|
| 用户明示确认(纠正原话/裁定) | +5 |
| 同型信号 ≥3 次 | +3 |
| 30 天内再次出现 | +2 |
| 30 天无新证据 | 软忘候选 -2 |

≥3 分晋级告警;软忘(30 天无新证据且未晋级)从候选表移除并记一行去向。

**裁定优先级**:可静态判定的错误优先进 lint/hook(`harness-call evo lint` relations / alint `.alint.yml`),rules 只收无法机械化的纪律——机械门永不疲倦,规则靠模型自觉。

## ④ 规则养成(固定格式)

新 rule 按固定字数与渐进风格落盘——三段加载:frontmatter 常驻上下文 → 正文 paths 命中时载 → 细节进 references:

```markdown
---
paths:
  - "<路径域 glob>"
---

# <规则名>(一句能力面)

- **祈使句动作纪律**,一条一行,每行 ≤80 字(判例压一行:"做 X 前先 Y(判例:Z)")
- 完整事故叙事不进正文,落 memory 判例或 references/cases.md
- 引用别的 rules 用路径,不复述其内容
```

硬性字数:正文 ≤60 行、每条纪律一行;超出 = 该拆分或外移 references。写完跑 `harness-call evo lint`(rules_paths 面把门 frontmatter)。

## 验证(下次 evo 第 0 步)

对照上次新落的 rule 逐条验证:对应错误信号是否不再现。仍再现 = 规则没写对或 paths 没盖住,回炉;确认兑现的 rule 不再动。工具面 backlog:`evo trace --file <路径>` 文件级反查、PreCompact 补抓(session-archive hook)。

## 边界

- 意图信号只进自省结论,不直接养规则——只有**错误**值得一条纪律
- 用户明确裁定"不改"的信号,记 memory 判例说明为什么,不落 rule
- 规则数量以覆盖为度:同 paths 域的新错误优先并入既有 rule 的新行,不新开文件
