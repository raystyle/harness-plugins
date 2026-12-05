---
paths:
  - "crates/harness-call/src/**"
  - "plugins/*/skills/**"
  - ".claude/evo.json"
---

# 治理工具面纪律(自省轮 2026-12-03)

## 纪律

- **写前查规则**:动笔前先读本规则块(paths 命中即载入);新文件无规则覆盖 = 先补规则再写(spec skill 查漏),不是先写后补
- **改必有规则**:凡改老文件,确认所改面有对应规则——无规则的面先立规则(spec 面)再动手;规则是改动的前置条件,不是事后文档
- **改 relations 引擎(lint.rs/relations.rs)后**:新门先造违例确认能红再绿;`harness-call lint` 六面 + `cargo test` 连跑
- **skill 变更走 harness-call release**:版本 bump 四面同步(plugin.json/marketplace/README/CHANGELOG)一条命令,不手工
- **SKILL.md 正文 ≤90 行**:细节外移 references/(官方渐进三层);references/ 文件必须被正文引用(孤儿门把守)
- **插件命令面变更**:src + setup 部署脚本 + README 三面同轮看(graph 边把门);命令摊平形(harness-call <cmd> 直达,无大命令前缀)
- **自省必走自己的工具道**:研究=gh-mcp;查询=openobserve MCP;降级写明正道与原因
