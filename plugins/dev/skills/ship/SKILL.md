---
name: ship
description: Production release readiness gate for this marketplace repo. Aggregates all existing gates (cargo tests, harness-call lint six faces, graph STALE, plugin validation) plus secret-leak and placeholder scans into one preflight report card with a single verdict, then prints the LAN takeover commands. Runs under a harness-call flow DAG (deps unmet = rejected). Use when the user says 封版、发版、能发了吗、可以部署了、发布前检查、release readiness、ship、preflight, or before pushing a version freeze. Do not use for single-gate compliance runs (lint skill), telemetry analysis (tlm skill), or rule drafting (spec skill).
---

# ship — 生产级封版检测

"版本固定了可以部署了"不是一句判断,是一张报告卡:每道门有结果行,全绿才算封版。**报告卡是产出物**:表 + verdict 一屏裁定。

## 流程控制(harness-call flow,先开轮)

```bash
harness-call flow start ship
```

五道门节点(tests/lint/graph/validate/gitleaks)并行可跑,report 收口(deps 门:五门不全绿,report 不许 done)。每门跑完 `harness-call flow done <run> <节点> "一句话结果"`。中断/跨会话续轮:`harness-call flow next`。

**执行器分派**(evo 插件 agents/):五道门可并行派 `verify`(只读,门结果由命令 exit code/输出取证);report 主会话聚合裁定——门的"绿"只认命令证据,子 agent 转述的"跑过了"不算。

## 五道门

| 节点 | 命令 | 绿判 |
|---|---|---|
| tests | `cargo test --release` | exit 0 且 **N>0**(零测试全绿 = 失败) |
| lint | `harness-call lint` | 五面全绿(relations:版本对齐/文档记载/MCP 归属/术语文风/alint) |
| graph | `harness-call graph` | STALE=0(事实源与派生物全同步) |
| validate | `bash .github/scripts/validate-plugins.sh` | 全插件 claude plugin validate 过 |
| gitleaks | `gitleaks git .` | no leaks found(**全 git 历史扫**,不只当前树——.work/mitm 进过 hvperv-harness 历史的判例;缺位装:`/d/ohmyenv/gitleaks` 或 PATH) |

## report 节点(收口,五门全绿才做)

报告卡 + 发布通道块:

```markdown
## 封版报告 — <日期> / config <ver> 等

| 节点 | 结果 | 证据 |
|---|---|---|
| tests | ✅ 19 pass | cargo test --release |
| lint | ✅ 五面绿 | relations 9 门 + alint |
| graph | ✅ STALE=0 | 4 边 ok |
| validate | ✅ 6 插件 | claude plugin validate |
| gitleaks | ✅ no leaks | 110 commits scanned |

**Verdict: SHIP / HOLD(红项)**
```

发布通道块(LAN 机接管,各机执行):

```text
claude plugin marketplace update harness-plugins
claude plugin update config@harness-plugins   # 及本轮变更的其他插件
# config 变更(二进制面)追加:
bash ~/.claude/plugins/cache/harness-plugins/config/<最新版本>/scripts/setup.sh
```

## 泄漏处置红线

gitleaks 红时**停发**:泄漏在当前树 → 修掉再跑;泄漏在 git 历史 → 停发并告知用户,由用户裁定历史重写(git filter-repo)——skill 不自动改历史。

## 边界

- 占位符(TODO/FIXME/XXX)是**提示项**不阻门(工程面允许过渡);密钥是红线
- 单门深挖走各自 skill(lint/tlm);ship 只做聚合与裁定
- gitleaks 与 evo lint 的 alint 门互补:gitleaks 管密钥,alint 管结构
