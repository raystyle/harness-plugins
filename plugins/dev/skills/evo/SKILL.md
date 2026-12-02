---
name: evo
description: 八相进化循环:需求驱动的全项目代码与文档换新。自省历史对话与记忆(ctxs+sessions)→ gh-mcp 检索先例 → 对比差距 → 改进·扫描·测试·验收(图依赖,改一处对齐全部代码/测试/文档)→ 遥测(openobserve)回流。当用户说"evo 一轮/进化这个项目/全换新"、重大需求落地后、或周期性体系升级时使用。
---

# evo — 八相进化循环

需求进 → 闭环出。一轮 evo = 把"需求 + 历史包袱 + 业界先例"全部喂进去,吐出"验证过、清理过、遥测可观测"的新状态。业界对齐:PDCA 循环 + SRE postmortem + 先例驱动开发 + Well-Architected 差距审查。

```text
┌───────────────────────────────────────────────────────────┐
│ ①需求 → ②自省 → ③研究 → ④对比                              │
│         sessions/memory  gh-mcp 先例  差距清单(吸收/改进)    │
│              ↓                                            │
│  ⑤改进 ⇄ ⑥扫描 ⇄ ⑦测试 ⇄ ⑧验收   ← 图依赖,非线性流水线      │
│  ── 四相咬合成图:改一处 → 代码/测试/文档全部连带对齐 ──        │
│                                                            │
│  ⑨遥测(OpenObserve)── 数据回流 → 下一轮 ②自省               │
└───────────────────────────────────────────────────────────┘
```

**核心机制:⑤⑥⑦⑧ 是图,不是流水线。** 改动一处(`harness-call evo graph deps <路径>` 反查),所有受影响的代码、测试、文档必须在同一轮对齐——graph health 全绿(STALE=0)才允许验收。不是"改完代码再补文档",而是图上每条边都闭合。

## ① 需求

入口:用户指令 / 遥测告警 / 自省产出的差距。需求要带验收形态(⑧ 用什么证明满足)。

## ② 自省(数据面)

历史对话两道:项目归档(`.claude/sessions/*.jsonl`)用 `harness-call evo trace`;跨会话/已结束请求检索用 **ctxs**(share 原语:`ctxs ls` / `ctxs search` 跨请求全文搜)。

```bash
harness-call evo trace .claude/sessions/<id>.jsonl --limit 10
ctxs search "<需求关键词>"          # 跨会话找历史裁定/反复踩坑
```

四组数(文件/事件/prompt/中断)+ 每文件意图轨迹。五类信号:

| 信号 | 数据特征 | 裁定去向 |
|---|---|---|
| 重复指令 | 同意图 prompt ≥2 次 | rule/lint(我第一次没做对) |
| 术语纠正 | "不要 X 应该 Y" | **受控词表 review**(见下) |
| 边界裁定 | 目录归属/什么不是什么 | ADR + graph 边 |
| 卡壳重试 | 同文件同意图编辑 ≥3 次 | skill 流程(批量收集) |
| 中断集群 | 时段中断密度高 | 方向性:记候选,下次自省对照 |

**受控词表 review**(术语纠正信号的晋级道,每轮 evo 跑):

1. ②自省收集全部术语纠正信号(ctxs search "不要/应该/写错" + 本轮会话)
2. 每条裁定:进词表 / 黑话豁免(『骑』类口语不进正式文档)/ 一次性事件(不改)
3. **ASCII 术语** → `.rumdl.toml` `[MD044] names`(rumdl 结构门禁之外的受控面,
   大小写/品牌名纠正,autofix)
4. **中文术语** → `prh.yml` 候选表(textlint-rule-prh,YAML 映射 `expected ← patterns`,
   可 autofix;攒够候选再接 textlint 道,须 node 工程)
5. 词表本身进 ⑥扫描:`rumdl check .` 零误报是词表质量门(有噪声 = 词表收窄)

记忆面:`.claude/memory/` 判例跨会话 corroborations 累积。历史包袱同轮点名——**换新不护旧**。

## ③ 研究(证据面)

gh-mcp 七工具(MCP `plugin:context:gh-mcp`)按需求域搜:

- 代码先例:`search_code` + `get_file_contents`
- 上游/活跃度:`search_repositories` + 仓库树
- 踩坑记录:`search_issues` + `get_issue`(负先例 = 别走这条路)
- 演进史:`search_pull_requests` + `get_pull_request`

本地先例:`.reference/` 或本机 `D:/repos/` 实现仓直读。**先例优先于自创**。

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

- **遥测道**:hook runlog(`~/.config/harness-plugins/state/`)、渲染耗时、性能基线 → OTLP 推 openobserve:
  `OTEL_EXPORTER_OTLP_ENDPOINT=http://<oo-host>/api/<org>`,
  `OTEL_EXPORTER_OTLP_HEADERS="Authorization=Basic <b64>,stream-name=<项目名>"`
- **回流**:遥测数据(慢查询/错误率/中断)成下一轮 ② 自省输入——循环真正咬合

## 周期与触发

- 触发:重大需求落地 / 用户"evo 一轮" / 周期性体系升级 / 遥测告警
- 每轮四件套:差距清单 → 换新 diff(graph 全绿)→ 测试证据 → 遥测基线
- 未晋级教训候选带指纹(信号+特征短句),跨会话累积,≥3 corroborations 晋级
