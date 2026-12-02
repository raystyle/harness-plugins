---
name: clean
description: Deduplicate a project's local Claude Code dev-system tooling against the harness-plugins suite — inventory the repo's local hooks, tools, and skills that overlap with the plugin surface (session archive, intent trace, system graph/lint, statusline), migrate them to the plugin implementations (harness-call evo trace/graph/lint, session-archive hook), verify parity with before/after runs, and remove the superseded local code. Use when the user says 消融、去重、统一插件体系、清理本地重合工具、clean the repo's tooling, or when a repo still runs its own intent-trace / system-lint / system-graph / archive-session scripts that harness-plugins already provides. Do not use for repo-specific gates with no plugin equivalent (those stay).
---

# clean — 消融本地重合工具,统一到插件体系

目标仓内自建的 Claude Code 开发体系工具(hook/tools/skill),与 harness-plugins 插件面重合的部分,消融迁移到插件实现——单一实现,多仓复用;仓专属门保留,只去重不拆功能。

## 重合对照表(先盘点,后动手)

| 本地实现(典型) | 插件面 | 迁移判定 |
|---|---|---|
| `tools/intent-trace.*` 会话意图轨迹 | `harness-call evo trace <session.jsonl>` | 消融:功能同(四组数+意图轨迹);CLI 换命令 |
| `tools/system-graph.*` 依赖图 health/deps | `harness-call evo graph [health\|deps]` | 消融:机制同(事实源→派生 mtime 边,外置 evo.json);边表按仓重种 |
| `tools/system-lint.*` 体系一致性检查 | `harness-call evo lint`(六面) | **部分消融**:通用面(skills/sessions/memory)归插件;仓专属检查(如 ADR 索引对账、hook 引用正本)留在仓内薄层 |
| `.claude/hooks/archive-session.*` + 补漏脚本 | config 插件 session-archive hook(plugin.json 注册)+ INDEX 同形 | 消融:卸本地 hook,settings 指插件注册面;补漏 = `harness-call hook session-archive`(可手动跑) |
| 本地 statusline 脚本 | config 插件 harness-call 渲染 | 消融:跑 setup 接线 |
| guard-dangerous / verify-evidence / adr-trigger 等仓专属门 | 无插件等价物 | **保留**,不动 |

## 流程(五步,每步有证据)

1. **盘点**:`ls tools/ .claude/hooks/` + settings.json hooks 段 + skills 目录,逐个对照上表;输出清单(保留/迁移/存疑三档),存疑项问用户
2. **基线**:迁移前把本地实现真跑一遍留证(intent-trace 输出、system-lint 退出码、system-graph health、sessions 目录状态)——这是对拍依据
3. **接线**:装/升级 config 插件(版本 ≥0.3.8);`harness-call evo lint` 红属预期(规则未种)——种 `.claude/evo.json` 边表(从本地 system-graph 的边表平移)与 relations(对照 harness-plugins 仓 `.claude/evo.json` 形)
4. **对拍**:插件实现跑同一输入,结果与第 2 步基线比对——四组数一致 / lint 发现集合不劣化 / graph 边覆盖不缩水;不一致 = 差距清单,逐项修(缺检查面就在仓内薄层补,不回退迁移)
5. **消融**:删本地重合实现(代码+测试+hooks 注册),git 一次提交记迁移;`CLAUDE.md`/`.claude/README.md` 同轮改指插件命令(所有 `node tools/intent-trace.ts` 字样换 `harness-call evo trace`)

## 迁移收益(首役实抓)

herdr-ccoe 首役(2026-12-02,42cb8f1)对拍抓出插件两个真 bug 并当场修:
memory 指针 CR 假阳性(CRLF 行尾把 CR 并进路径)、markdown_links 把自然
语言链接文本当路径——**对拍不是仪式,是插件质量的第二数据源**:每消融
一个仓,插件面就被真实语料压一遍。首个实验场:herdr-ccoe。

## 边界

- 仓专属门(guard-dangerous 等)没有插件等价物——保留,这是设计不是遗漏
- 迁移后新机零自建:装插件 + 跑 setup 即得全套;这就是消融的验收形态
- 对拍不一致时优先怀疑规则没种全,其次才是插件缺检查面;补面走 evo 流程(harness-plugins 仓提 gap),不本地 fork
