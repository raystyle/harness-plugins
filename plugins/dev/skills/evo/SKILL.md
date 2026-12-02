---
name: evo
description: Eight-phase evolution loop that renews a whole project's code and docs from a single requirement. Reflects on session history and memory (ctxs + sessions), researches industry precedents via gh-mcp, converts gaps into a fix list, then improves, scans, tests, and accepts as one dependency graph — any change drags its code, tests, and docs into the same round. Telemetry flows back into the next loop. Use when the user says "evo 一轮"、"进化这个项目"、"全换新", after a major requirement lands, or for periodic system upgrades.
---

# evo — 八相进化循环

需求进 → 闭环出。一轮 evo = 把"需求 + 历史包袱 + 业界先例"全部喂进去,吐出"验证过、清理过、遥测可观测"的新状态。业界对齐:PDCA 循环 + SRE postmortem + 先例驱动开发 + Well-Architected 差距审查。

```text
①需求 → ②自省 → ③研究 → ④对比 → ⑤改进 ⇄ ⑥扫描 ⇄ ⑦测试 ⇄ ⑧验收
                                       ⑨遥测回流 → 下一轮②自省
```

**核心机制:⑤⑥⑦⑧ 是图,不是流水线。** 改动一处(`harness-call evo graph deps <路径>` 反查),所有受影响的代码、测试、文档必须在同一轮对齐——graph health 全绿(STALE=0)才允许验收。不是"改完代码再补文档",而是图上每条边都闭合。

## ① 需求

入口:用户指令 / 遥测告警 / 自省产出的差距。需求要带验收形态(⑧ 用什么证明满足)。

## ② 自省(需求理解 + 两线交叉)

先理解需求本身(用户要什么、验收形态是什么),再对两线历史交叉分析——**意图线**解释"为什么改",**事实线**解释"改成了什么样",对照出偏差与病灶。

**意图线(对话历史)**:项目归档(`.claude/sessions/*.jsonl`)用 `harness-call evo trace` 看每文件意图轨迹;跨会话用 **ctxs**(`ctxs search "<需求关键词>"`)找历史裁定与反复踩坑。

```bash
harness-call evo trace .claude/sessions/<id>.jsonl --limit 10
ctxs search "<需求关键词>"          # 跨会话找历史裁定/反复踩坑
```

**事实线(代码修改历史)**:对需求涉及的路径跑 `git log --oneline --follow <路径>`(改了几轮、每轮解决什么、哪些在反复修补)。同文件 ≥3 轮修补 = 结构问题信号,不是继续打补丁的许可。

**交叉分析产出**(进 ④ 对比的输入):

| 信号 | 数据特征 | 裁定去向 |
|---|---|---|
| 重复指令 | 同意图 prompt ≥2 次 | rule/lint(第一次没做对) |
| 术语纠正 | "不要 X 应该 Y" | **受控词表 review**(见下) |
| 边界裁定 | 目录归属/什么不是什么 | ADR + graph 边 |
| 反复修补 | 同文件同意图编辑 ≥3 次 / git 同文件连续 fix | 结构重构(进 ④) |
| 中断集群 | 时段中断密度高 | 方向性:记候选,下次自省对照 |

**受控词表 review**(术语纠正信号的晋级路径,每轮 evo 跑):

1. ②自省收集全部术语纠正信号(ctxs search "不要/应该/写错" + 本轮会话)
2. 每条裁定:进词表 / 黑话豁免(口语不进正式文档)/ 一次性事件(不改)
3. **ASCII 术语** → `.rumdl.toml` `[MD044] names`(rumdl 结构门禁之外的受控面,
   大小写/品牌名纠正,autofix)
4. **中文术语** → `prh.yml` 候选表(textlint-rule-prh,YAML 映射 `expected ← patterns`,
   可 autofix;攒够候选再接 textlint,须 node 工程)
5. 词表本身进 ⑥扫描:`rumdl check .` 零误报是词表质量门(有噪声 = 词表收窄)

记忆面:`.claude/memory/` 判例跨会话 corroborations 累积。历史包袱同轮点名——**换新不护旧**。

## ③ 研究(业界最优对标)

由**需求 + ②的自省结论**驱动,不是泛搜:自省发现的每个具体问题转成检索锚点,去找"这个问题业界做得最好的是谁"。

**选对标物的次序**:官方/第一方出品 > 同域高星且活跃 > 标准实现;**工具与库优先于自研代码,代码片段优先于文字描述**——能引用依赖就不抄形,能抄标准形就不自创。

gh-mcp 四层证据,每层回答一个问题:

| 层 | 工具 | 回答什么 |
|---|---|---|
| 项目层 | `search_repositories` | 这个领域做得最好的项目是谁(stars/活跃度/官方出品) |
| 实现层 | `search_code` + `get_file_contents` | 它的这套功能具体怎么写(抄标准形,注明出处) |
| 演进层 | `search_pull_requests` + `get_pull_request` | 这功能怎么改到今天这样(对照我们的演进差距) |
| 踩坑层 | `search_issues` + `get_issue` | 它避开了什么(负先例 = 别走这条路) |

深度分析单个大仓用 `graph_build`/`graph_query`(知识图查调用链,比逐文件读高效)。

本地先例:`.reference/` 或本机实现仓直读。**先例优先于自创**。

## ④ 对比

差距清单(落 memory 或 issue):

| 差距 | 动作 |
|---|---|
| 业界成熟方案,我们没有 | **吸收**(引依赖/抄标准形,注明出处) |
| 我们有但落后先例 | **改进**(对照补齐) |
| 先例也不解决 | 自创(记 ADR) |

## ⑤⑥⑦⑧ 图依赖四相

**⑤ 改进**(实施):按差距清单改代码。每次动手前:

```bash
harness-call evo graph deps <改动路径>   # 反查:哪些面连带
```

**⑥ 扫描**(一致性):改动落盘后:

```bash
harness-call evo graph                  # STALE 边 = 未同步的账
harness-call evo lint                   # 四面 + 项目扩展项
```

STALE 边不清零不进 ⑦:事实源改了,派生物(README/索引/配置/调用方/测试)必须同轮回看。旧兼容壳、死代码、过时注释同轮清除——激进换新不留过渡层。

**⑦ 测试**:图上受影响的测试面连带跑:

- **先红后绿**:新测试先故意破坏确认失败,再恢复通过
- **退出码断言**:`&&` 链每环可见
- **实弹优先**:单测过 ≠ 功能对,CLI 真跑、transport 连真端
- 测试数非零(N=0 全绿 = 失败)

**⑧ 验收**:graph health 绿 + lint 绿 + 测试绿,三绿齐才验收;实跑核心路径记耗时/输出/异常,对比基线。

## ⑨ 遥测(回流)

openobserve 自建(ohmymcp compose;OTel 标准协议,零私有 SDK):

- **遥测数据面**:hook runlog(`~/.config/harness-plugins/state/`)、渲染耗时、性能基线 → OTLP 推 openobserve:
  `OTEL_EXPORTER_OTLP_ENDPOINT=http://<oo-host>/api/<org>`,
  `OTEL_EXPORTER_OTLP_HEADERS="Authorization=Basic <b64>,stream-name=<项目名>"`
- **回流**:遥测数据(慢查询/错误率/中断)成下一轮 ② 自省输入——循环真正咬合

## 周期与触发

- 触发:重大需求落地 / 用户"evo 一轮" / 周期性体系升级 / 遥测告警
- 每轮四件套:差距清单 → 换新 diff(graph 全绿)→ 测试证据 → 遥测基线
- 未晋级教训候选带指纹(信号+特征短句),跨会话累积,≥3 corroborations 晋级
