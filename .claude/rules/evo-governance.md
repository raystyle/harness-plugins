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
- **写必有流程**:`harness-call flow start` 开轮再动笔——写走 adr 流程(research→pitfalls→implement→decision),改走 refine,规则补全走 spec;流程未开轮就写 = 裸写,flow 状态可查(裸写零豁免)
- **读必有流程**:读仓先看规则(paths 域已指路)+ 意图轨迹(`harness-call trace` 查这仓改过什么);读知识先 vault 搜索三层(search→tags→list);读业界先 gh-research;零流程盲读 = 重复研究或踩已知坑
- **新写必有参照**:凡新建文件/新起实现,先找业界参照(gh-mcp 先例研究 / 仓内同形文件)——零参照自创须在决策笔记记原因;参照优先级:仓内标准形 > 业界先例 > 自创
- **参照必有记录**:参照落 vault(brainmd research 笔记)或决策笔记"备选/参照"节——带可回溯的出处(repo/链接/commit),口说无凭;下次同域新写先查既有参照记录(搜索三层),不重复研究
- **写完必有验证**:写完即验,不留"待验"——代码:红绿测试 + lint 六面 + graph STALE;skill:evals 用例对触发语;hook:实弹载荷三形(命中/放行/fail-open);文档:relations 门把守。验证结果进提交信息,不进事后补验
- **验证必有流程**:验证也是流程节点不是散动作——ship 五门(tests/lint/graph/validate/gitleaks)flow DAG 收口,门门有结果行;单门深挖走各自 skill,聚合裁定走 ship 报告卡;验证未过 flow 不许 done
- **改 relations 引擎(lint.rs/relations.rs)后**:新门先造违例确认能红再绿;`harness-call lint` 六面 + `cargo test` 连跑
- **skill 变更走 harness-call release**:版本 bump 四面同步(plugin.json/marketplace/README/CHANGELOG)一条命令,不手工
- **SKILL.md 正文 ≤90 行**:细节外移 references/(官方渐进三层);references/ 文件必须被正文引用(孤儿门把守)
- **插件命令面变更**:src + setup 部署脚本 + README 三面同轮看(graph 边把门);命令摊平形(harness-call <cmd> 直达,无大命令前缀)
- **自省必走自己的工具道**:研究=gh-mcp;查询=openobserve MCP;降级写明正道与原因
