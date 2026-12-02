---
name: lint
description: Full-project compliance scan for directory structure, files, and document content. Wires the gate stack (harness-call evo lint relations + alint + rumdl + syntax checks) into a project, runs all gates, adjudicates every finding (fix / add rule / baseline with reason), and hardens project-specific invariants as new declarative rules. Use when the user says 扫描项目、合规检查、目录结构、文档合规、lint 一轮、gate the repo, or before a release, or when a project has no structural lint yet. Do not use for intent analysis and rule formation (evo skill) or production telemetry (openobserve skill).
---

# lint — 项目合规扫描(目录结构 / 文件 / 文档内容)

三层扫描:目录结构(该有的有没有、命名对不对)→ 文件(语法/内容合规)→ 文档(结构/链接/术语/版本记载)。全部声明式规则化,能机械判定的绝不靠人眼。

## 门栈(四道门,按序跑)

```bash
harness-call evo lint          # 六面:skills/sessions/memory/evo/relations/alint(relations = evo.json 声明的跨文件一致性)
alint check                    # 仓级结构门:.alint.yml(105 规则族:文件存在/命名/内容/配置值/跨文件关系/CI 钉扎)
rumdl check .                  # markdown 结构门(91 规则,项目自持 .rumdl.toml 豁免)
harness-call evo graph         # 事实源→派生物 STALE 边(未同步的账)
```

补位语法门(无固定工具,按项目栈):`bash -n *.sh` / `python -m py_compile` / `cargo clippy` 等。

## 首次接入(项目还没有门时)

1. **alint**:`alint init` 起步,或从最近形抄 `extends: [oss-baseline@v1, agent-context@v1]` + 项目专属规则(参照 harness-plugins 仓 `.alint.yml` 的 Claude 体系四门)
2. **relations**:种 `.claude/evo.json`(进 git)——对照 harness-plugins 仓的形:plugin_parity / version_documented / dir_complete / markdown_links / agent_context / adr_structure / rules_paths / term_rules,按项目取用
3. **rumdl**:`rumdl init` 起步;中文仓豁免参考:`disable = ["MD013", "MD041"]` + `MD024 siblings_only`
4. **CI**:门进 workflow(每 push 跑;alint 装 `curl -fsSL https://alint.org/install.sh | bash`)

## 逐发现裁定(三档,不允许第四档)

| 裁定 | 动作 |
|---|---|
| **修** | 真问题,当场修(结构缺失/断链/失同步) |
| **立规** | 同型问题会再来 → 声明新规则(relations 加 kind / .alint.yml 加 rule),让门记住 |
| **基线** | 历史遗留暂不动 → `alint baseline` 记指纹,新增违例仍拦;**带理由注释**,不带理由的基线无效 |

## 红绿纪律

- 每道门退出码可见(`&&` 链,不用 `;` 吞)
- 新立的规则先造违例确认能红(先红后绿),再清违例转绿——没红过的门不算门
- 全绿后记录:哪几道门、几个发现、各档去向——这是本轮合规基线,下轮对照

## 边界

- lint 管**结构与内容合规**,不管行为正确(测试/实弹归项目测试面)
- 意图分析与规则养成归 evo skill;lint 只消费规则、执行门
- 规则噪声 = 规则质量问题:误报的规则当轮收窄或删除,不教使用者忽略告警
