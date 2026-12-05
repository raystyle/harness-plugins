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
- **流程必有文件边界**:flow 节点声明 write glob(evo.json 对象形 `{"deps":[], "write":["..."]}`),流程运行中 flow-guard hook 对边界外 Edit/Write deny;全项目级流程(gov 治理/ship 封版)write=`**` 一个文件不漏,需求级流程(adr/refine/spec)按改动面收窄;数组形节点 = 无边界模式(兼容存量,新声明一律对象形)
- **意图对流程**:不同意图走不同流程,不许错道——新功能=adr、存量改进=refine、规则补全=spec、消融治理=gov、封版=ship、遥测分析=tlm、合规单查=lint、环境运维=runtime;意图模糊先问清再开轮,错道流程产出不被验收(如新功能走 refine = 绕过先例研究)
- **流程六概念唯一含义**:边界=flow 节点 write glob(可写域);锚=graph 事实源(派生物必须回看,vault 引用叫链接不叫锚);覆盖=文件集 ⊆ 声明集(md 白名单/规则 paths);目标=flow 节点(带 deps 待完成单元);门=lint/hook/ship 的程序判定(非 agent 自评;同步门=lint/hook 编辑提交时点,异步门=ship/tlm 发布运行时点);产物=流程输出,须有归宿(flow 状态/vault/测试/git,无归宿=流程债务)。同词两义时以上表为准
- **流程五动态概念**:收敛=全节点过门即收轮(loop 终止条件);回喂=验证结果改进下轮输入(规则学习,纪律链尾回链首);传播=事实源变→派生物链动(STALE 驱动回看);污点=改动影响面(`graph deps <路径>` 反查,改前必查);闭环=deps 传递闭包定可跑集。loop(时间维)×graph(结构维)正交:一轮回=graph 一次遍历,静态六+动态五合成完整流程语义
- **loop AB 验收与回退**:每轮循环收轮前实际验收"改进了吗"——AB 对照(A=轮前基线快照,B=轮后实测,数字说话:测试数/覆盖%/lint 数/耗时/遥测指标);**没改进 = 改进失败,不许顺滚下轮**——触发自省回退循环:①先回退改动(git,保住已知好态)②自省找失败因(方案错/参照错/执行错,记决策笔记 rejected 态)③带新理解重开轮;连续两轮无改进 = 停轮问用户(方向性问题,不是执行问题);禁止"改了就是改了"的无验收顺滚
- **自省的关键工具 = 遥测+flow+graph 三件**:AB 的 B 侧数字来自遥测(token/错误率/耗时,mcp2cli 程序化查,org cc_telemetry);轮次状态与回退点来自 flow(runs/steps 表是循环的账本);改动影响面来自 graph deps——自省不是"想一想",是三工具出数;单轮自省产物进 vault(决策笔记 rejected 态/审计笔记),跨轮趋势靠遥测时序
- **证据五概念(评估维)**:验收=需求满足的可判证明(开工前定形态、收工执行,不是装饰是节点产物);评估=产物好坏分级(evals 管 skill 面;RSI 三级管体系面——task gain 单轮/retained gain 留存/improver gain 机制改进,自评必报级防吹);性能=资源维度量化(benchmark 开发面受控测量+tlm 生产面真实流量,两面);AB 对照=改动的因果归因(A=改前基线 B=改后,其余变量钉死;gov 对拍/refine 基线回验/参照选型通用形)。16 概念三维正交(structure×time×evidence)
- **遥测驱动的 RSI 循环**:子 agent 三角色是 RSI 执行器——执行(fork+worktree)/验证(Explore 只读)/评估(eval 子 agent 判分 SKILL);每轮 gov/audit/refine 收轮 AB 的 B 侧必含遥测项(hook 命中数/事件分布/token 趋势,mcp2cli 查 cc_telemetry org);hook 遥测双道交叉验证(CC hook_execution 事件 = 外层执行状况,harness-call hook.* span = 内部逻辑状况);RSI 三级证据自动采集:retained=遥测时序 A/B 对比,improver=机制变更前后同查询对比
- **递归自进化(RSI)定位**:本体系=harness-level persistent self-improvement(refine 改代码/spec 规则/memory 判例/vault 知识四留存面),md-guard 判例→引擎化=已发生的 improver gain;改自己机制时门不许改坏(md-guard deny+fail-open 是 RSI 安全面对应物)
- **裁判选手分离**:写与验不同体——编排/门在主会话(harness-call flow),执行派子 agent(Agent tool:fork 带上下文实现 / Explore 只读验证);大块实现进 worktree(EnterWorktree,主工作区不被污染);验证节点派只读子 agent 独立裁决,收轮门=程序验(lint);同一体既写又自验 = 既当裁判又当选手,禁
- **子 agent 上下文双向纪律**:隔离的是**上下文窗口,不是任务知识**——方向一(入,反孤岛):派单给足任务上下文(意图/文件路径行号/判例 vault 链接/验收标准/边界),fork 继承上下文也点明焦点,brief 写不全不开工;方向二(出,反污染):子 agent 在隔离窗口干活**就是为了保护主会话全局上下文**——海量工具噪音/试错过程/中间读物留在子窗口,只回传结论与产物引用,不让执行细节污染编排上下文;两个方向不矛盾:任务知识全进,执行噪音全留
- **子 agent 并发上限 5**:批量派子 agent(研究/eval/验证)同时在场 ≤5 个(用户裁定 2026-12-05,token 预算约束)——workflow 脚本分批推进(每批 5),手动派发同守;fan-out 超限 = 分批串行,不是砍任务量
- **派单前问能力饱和**(arXiv 2512.08296):单 agent 基线已高的任务加 agent 负收益(>45% 准确率即能力饱和,β=-0.236)——派单前先问"主会话直接干得了吗",lint 单查/小改/单文件修复/顺序规划类不派子 agent;工具密集的活 MCP 全套给单角色不拆分(多 agent 碎片化 token 预算,β=-0.096);无验证瓶颈的独立并行错误放大 17.2×,中心化验证压到 4.4×——凡 fan-out 必带 verify/judge 收口
- **子 agent 产物必验**:回报不算交付,验收才算——执行类产物过程序门(lint/测试,agent 自述"已完成"不采信);研究类产物验源(参照准入门槛+出处可溯);验证类子 agent 本身是裁判,其结论抽验一处即可;产物零验收就采纳 = 裁判选手分离名存实亡
- **graph 喂子 agent 上下文**:graph 不只是审计图,是子 agent 的上下文供给器——派单 brief 的关联文件/影响面来自 `graph deps <路径>`(污点反查)、code_anchor 锚位(结构定位)、evo.json 边表(事实源→派生物链);子 agent 拿到的不是"改这个文件"而是"这是它在体系图里的位置与波及面"——闭环:graph 定位 → 子 agent 执行 → 门验 → 产物回锚 vault,全链可溯
- **流程吸收原生工作流**:flow 只做编排语义(节点/deps/边界/门),执行器用 Claude 原生能力(Agent 子 agent/worktree/后台任务)不另造;跨机器编排归 herdr hc。分工:flow=编,harness=执
- **命名按类分风格**:流程 skill = 单词动作(adr/spec/refine/gov/ship/lint/tlm/runtime,禁止复合);工具 skill = kebab-case(brain-md/search-fetch/gh-research,域缩写判例保留:ctxs/mcp2cli);产品域 skill = `<产品>-<名>`(herdr-*/officecli);改名破坏触发习惯与 marketplace 连续性,仅违例归正不批量改名
- **读必有流程**:读仓先看规则(paths 域已指路)+ 意图轨迹(`harness-call trace` 查这仓改过什么);读知识先 vault 搜索三层(search→tags→list);读业界先 gh-research;零流程盲读 = 重复研究或踩已知坑
- **新写必有参照**:凡新建文件/新起实现,先找业界参照(gh-mcp 先例研究 / 仓内同形文件)——零参照自创须在决策笔记记原因;参照优先级:仓内标准形 > 业界先例 > 自创
- **参照必有规则**:参照不是抄形——选中的参照须转成可执行规则或声明(relations kind / hook / rule / 测试),抄回来但没门把守 = 参照流失;先例:md-guard 就是从 herdr-ccoe 三坑判例转成的 deny hook
- **规则必有标准**:每条规则必须能判定合规——判定物是标准(测试断言/lint 违例输出/门槛数值/触发语),说不出"怎么算违反"的规则是愿望不是规则;标准写进规则正文或挂 relations 声明,不另养文档
- **标准必须验证合规**:标准定了就要跑——规则生效当轮即造违例确认能红(判例纪律),合规态持续由 lint 五面/测试/ship 门回验;规则长期零触发 = 标准失真,回炉重写(spec verify 节)
- **参照必有记录**:参照落 vault(brain-md research 笔记)或决策笔记"备选/参照"节——带可回溯的出处(repo/链接/commit),口说无凭;下次同域新写先查既有参照记录(搜索三层),不重复研究
- **参照必有准入门槛**:参照不是搜到什么算什么——repo 参照须过门槛:星数与本域量级匹配(通用工具 ≥1k、领域工具 ≥100 或官方出品)、近半年有 push(活着)、issue 处理可见(修过 bug 非僵尸);Bing 结果按标题-查询相关性筛,弱相关不采;同类至少对照 2-3 个再选头部,单样本无对照不成参照;门槛不过 = 降级为线索继续搜,不硬凑
- **检索过程合规**:research 节点过程可追——检索词、命中 repo 数、入选/淘汰名单与理由落 vault research 笔记(结构:门槛→命中→对照→选中);零记录的"找到就好"检索 = 下轮重做
- **写完必有验证**:写完即验,不留"待验"——代码:红绿测试 + lint 五面 + graph STALE;skill:evals 用例对触发语;hook:实弹载荷三形(命中/放行/fail-open);文档:relations 门把守。验证结果进提交信息,不进事后补验
- **验证必有流程**:验证也是流程节点不是散动作——ship 五门(tests/lint/graph/validate/gitleaks)flow DAG 收口,门门有结果行;单门深挖走各自 skill,聚合裁定走 ship 报告卡;验证未过 flow 不许 done
- **改 relations 引擎(lint.rs/relations.rs)后**:新门先造违例确认能红再绿;`harness-call lint` 五面 + `cargo test` 连跑
- **skill 变更走 harness-call release**:版本 bump 四面同步(plugin.json/marketplace/README/CHANGELOG)一条命令,不手工
- **SKILL.md 正文 ≤90 行**:细节外移 references/(官方渐进三层);references/ 文件必须被正文引用(孤儿门把守)
- **插件命令面变更**:src + setup 部署脚本 + README 三面同轮看(graph 边把门);命令摊平形(harness-call <cmd> 直达,无大命令前缀)
- **自省必走自己的工具道**:研究=gh-mcp;查询=openobserve MCP;降级写明正道与原因
