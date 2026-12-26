# Changelog

## harness-graph

- **0.6.2** — MCP 连接故障处理入册:CONNECTION_CLOSED 根因链(孤儿 serve/锁残留/失败缓存)+ 四步修复序 + 预防(持库禁 rm -rf,清库走 DETACH DELETE)
- **0.6.1** — 编排定位升级:子代理从「可委派」改为默认——research 步骤 2-3 默认走 researcher,flow 建图前默认走 investigator(代码库相关任务)
- **0.6.0** — 子代理编排:researcher(调研执行:gh 三层搜+沉淀图,步骤 2-3 整体委派)+ investigator(flow 建图前只读调查:任务拆分建议),均 ds-cc-flash;两 skill 接入编排段
- **0.5.0** — 定局形:harness-research + harness-flow 合并为 harness-graph(一个插件,两 MCP[research/flow 各挂 .research//.flow/]+ 两 skill[research/flow])——图域一个安装选择单元

## harness-core

- **1.0.0** — 三合一(line+hooks+bash 合并为一个安装选择单元):statusline + 四挂点 hook + bash skill + hook 规范;业界粒度研究裁定(官方 hookify 多面合一判例):拆分判据是「用户独立安装选择」而非代码组织——三件强耦合(共享二进制/规则分散机制)实为一个选择单元

## harness-line

- **0.5.0** — statusline 新增 Goal 行(会话任务面:☑ done/total ❯ 首个未完成任务名,载荷 session_id 直读 ~/.claude/tasks/<sid>/*.json 落盘)与 Cron 行扩展 loop 探测(.claude/loop.md 存在即 ↻ loop.md;数据源从官方 claude.exe 二进制抽字符串实锤:durable cron 落 scheduled_tasks.json,session-only 纯内存不落盘);GitHub 全域唯一 todos 状态栏先例 Alexander-Prime/claude-todo-statusline(自建 md + 进度条)对照后选 CC 原生任务落盘,零自建文件
- **0.4.0** — Git 行新增远端差集:Push ↑n(领先 origin)/Pull ↓n(落后 origin),解析 git status 分支头 [ahead N, behind N] 跟踪段;零新子进程(同一 git status 输出),无差集不显示,无上游分支不显示
- **0.3.0** — statusline 新增 SKILL 行:本会话用过的 skill 按时序显示——读载荷 transcript_path 的会话转录 JSONL,扫 assistant 消息 name=="Skill" 的 tool_use 块取 input.skill 去重;gh 前例研究(CCometixLine ⭐3590 的 companion 桥/transcript 解析两路线对照)后选转录直读,零新组件
- **0.2.0** — statusline 恢复 MCP 行(三源推导:全局/项目 settings mcpServers + 已启用插件的 .mcp.json 与 plugin.json mcpServers 字段);crate 0.2.0
- **0.1.1** — setup crate 寻址三序:缓存安装态(无 crates/)回退 marketplace 克隆;无源码时沿用现有二进制并告警,不静默跳过(Mac 实弹:构建失败后部署位残留 0.8.4 旧件);shellcheck SC2086 修
- **0.1.0** — 第一个版本:statusline 渲染器(Model/Ctx 色阶条/Time/MCP/LSP/Git Tag+N/Dir/Cron/HOOK 行),setup 构建部署 harness-call 二进制 + statusLine 接线

## harness-bash

- **0.5.0** — once hint:规则新字段 once(每会话只提示一次)——bash-skill-load-once 规则在会话首条 Bash 命令前提示加载 bash skill 一次(状态落 <项目根>/.claude/state/hint-<规则>-<session_id>);env 依赖测试合并串行(并行竞争 CLAUDE_PLUGIN_ROOT)
- **0.4.0** — hook hint:违规形软提示规则(新 kind: hint = 放行 + additionalContext,不 deny 不改写):timeout >600000 clamp 坑与 tail -f 永不退流两条,均指路 bash skill 纪律;规则引擎 kind 分支 + 测试
- **0.3.0** — bash skill 业界先例校准(gh 研究:5 源对照入 .graph/research):①600s timeout 硬顶+静默 clamp 论据(testng 判例);②Monitor 三分形态(一次性/已知终点/持续)与官方输出纪律(行动行≠报喜行,禁管道原始日志,事件过多自动停);③Monitor 生命周期边界(工作期间可靠,回复后随时停——长时监听走引擎会话形);④后台 agent 内条件等待用前台有界 until;⑤单 shell 调用并行 wait 技巧(questdb)
- **0.2.0** — 新增 bash skill:CC 工具内 bash 命令纪律——命令分类(阻塞/非阻塞:≥10s 一律 run_in_background;永不退命令走 Monitor until-loop;有状态失败先查半完成态不无脑重跑)+ Win 路径正斜杠纪律
- **0.1.0** — bash 域 hook 宿主:tool-hint-pre 挂点注册(规则集门)+ bash-fix 路径改写规则(Win 盘符反斜杠 → 正斜杠 updatedInput);hook 规范正文在此(四挂点/规则文件形/发现面/优先级)——注册集中规则分散,其他插件经 rules/tool-hint-pre.json 生效各自规则(规则发现:CLAUDE_PLUGIN_ROOT → 全部已装插件 installPath/rules/ → 内嵌兜底;同名规则首见优先)

## harness-hooks

- **0.3.1** — iii-guard 规则下线(用户裁定);PreToolUse 注册移交 harness-bash(规则规范跨插件);规则宿主位 rules/ 保留
- **0.3.0** — hook 面重构:基础 hook 架构落地。四个基础 hook 挂点(tool-hint-pre/post/fail/edit),iii-guard 与 bash-fix 降级为 tool-hint-pre 的规则集(rules/tool-hint-pre.json 配置驱动:deny 两规则 + win_paths_to_forward_slash 改写规则);规则查找序 = 插件目录 → 编译内嵌默认(include_str 兜底,规则文件丢失不裸奔);条件面 tool/command_has_word/command_contains/not_contains/flag_num_ge/platform,不做通用 DSL
- **0.2.0** — 新 hook iii-guard(PreToolUse/Bash deny 门):iii call --timeout-ms ≥120000(长阻塞占工具槽,CLI 先断 worker 结果拿不到)与 iii observe 无 --once(永不退流订阅)两条 deny,文案指路非阻塞三形(run_in_background / Monitor / 引擎侧 exec_bg·durable::publish·会话形);crate 0.2.0
- **0.1.0** — 第一个版本:Bash hook 四注册(bash-fix Windows 盘符路径修复/tool-hint-post 提示/tool-hint-fail 修复提示/tool-hint-edit 注释纪律),派发由共享二进制 harness-call,fail-open;本地 debug 日志 HC_DEBUG=1

## harness-bus

- **0.4.0** — call skill 新增「脚本 worker」节(code-runner 已部署,全链路实弹):run 一次性/keep 保活、register_function 发布持久总线函数(function_id/lang/source 三参,source 形 node=export handler/python=def handler)、teardown 拆除;iii 全局(call/observe/registerFunction)让脚本承载持久反应——Rust worker 门槛降为写脚本;输出帽三面(result 32KB/stdout/stderr 16KB);失败语义(脚本报错是响应非总线错误)
- **0.3.0** — call skill 新增「编排」节(grok 调研实测):单条 call 阻塞语义、非阻塞三形(exec_bg+事件泵 / durable::publish 队列 / 会话形)、fp::pipe/batch 引擎侧变换四限(不嵌套/shell 拒/preview 8000/外层 timeout)、bash 调度器形与 III_CALL_DEFAULTS、持久反应必须驻留 worker 的边界
- **0.2.0** — call skill 回归更新(2026-12-25 全表面实弹):速查表扩至 ~440 函数/31 worker(五主 worker 详表 + 26 worker 概览 + default 域清单);新坑入册——私有函数 FORBIDDEN(ui-runtime::fence/cron::on-tick 只能 observe)、远端文件面路径在 pod 解析(Git Bash mangle 防转:双斜杠前缀或 --json 传参);memory bank_not_found 判例(list 先 bank::list);note 返回 MCP content 包装形;harness::status 要 session_id
- **0.1.0** — 第一个版本:iii-cli skill(舰队使用面——连接 :80 铁律/-n ccoe 命名域/call 五硬规则含参数真名反例/三平台引号差异/observe 事件面/已装函数速查 herdr 23·note 19·grok 7·memory 20·directory 42);专注函数使用,worker 开发面后置

## 仓库级

- **命名统一** — 插件三件改名:harness-statusline → harness-line(缩写)、harness-bash-hooks → harness-hooks(去 Bash 域限定,hook 面含 Edit/Write 域)、harness-iii → harness-bus(能力域风格)+ skill iii-cli → call(动作名,与插件名不重叠)

## harness-research

- **0.5.0** — MCP 键 harness-research → research(全名 mcp__plugin_harness-research_research__*)
- **0.4.1** — 插件定名 harness-research(目录/插件名/MCP 名统一,告别 graph 名):原 harness-graph 改名,skill 面 = research/flow/bash 域对齐三件;工具全名 mcp__plugin_harness-research_harness-research__*

## harness-graph

- **0.4.0** — 重组:flow 域拆出(见 harness-flow);MCP 键 mdgraph→harness-research(研究库语义名,全名 mcp__plugin_harness-graph_harness-research__*);库目录 .graph/research → .research/(数据文件级迁移);skill 面收敛为域对齐三件(research/flow/bash)——graph skill 并入 research skill 作「库操作」节,Cypher 操作与调研流程一面承载

## harness-flow

- **0.4.0** — MCP 键 harness-flow → flow(全名 mcp__plugin_harness-flow_flow__*)
- **0.3.0** — flow skill 方法论集成:①建图前置复杂需求走 plan mode(计划步骤=Task 节点);②spec 节点(kind:spec 收验收标准,实现任务对照验收);③TDD 任务(kind:tdd,红绿重构内循环,不跳 red);④子代理委派纪律(隔离活给 Agent 并行,图与 TaskCreate 留主会话)
- **0.2.0** — flow skill 补「库操作」节(与 research skill 同构):读写形(全图状态/可执行任务/回连链/批量建图)+ 归档规约 + 边界坑(单进程/WAL/name 纪律)
- **0.1.0** — 新插件:harness-graph 拆分的 flow 域。flow MCP 挂 .flow/(单次开发任务图,markdown 图存储,用完可清);flow skill = Task 工具 × 任务图:有向有环(NEXT 计划序 + BACK 执行后回连带 why),双写纪律(图是结构真相,Task 工具是执行面板),回连查询即计划偏差复盘

## harness-graph


- **0.3.2** — research skill 流程补第 0 步(需求理解与复述:原始诉求→专业研究目标,研究问题/范围/产出形三要素,可判定完成;跳过直接 gh 搜=对错误问题做正确研究)+ 收根三件(构成/裁决回填、status 翻面、任务索引查询:Requirement 根节点即归档索引条目)
- **0.3.1** — 命名规范入册(业界三流对照:MADR/Rust RFC/Obsidian vault):文件名=name=kebab-case(MADR 0005 同款裁定),不加编号前缀(MADR 0006 use-names-as-identifier:图查询走 name,编号冗余),Repo 保留 owner/repo 斜杠形(gh 心智模型),label 目录大写与 Cypher 标签一致
- **0.3.0** — 研究文档章节结构定稿:env 按 label 配置章节属性表(Repo=text,定位,贡献,裁定;Pitfall=text,根因,fix,复发;Requirement=text,背景,方法,构成,裁决;File=text,机制,角色)——text 落正文,中文属性名各渲染 `## 章节`(Obsidian 大纲导航);research skill 章节模式入册(缺章节的属性不建)
- **0.2.9** — research skill 内容深度规范:按 label 定 text 深度(Requirement=背景/方法/构成/裁决,Repo=定位/贡献/裁定,File=机制/角色,Pitfall=症状/根因/复发+fix 解法),禁推测性注记,一行内容=没沉淀;

 分段渲染规则入册(实弹发现:research 图 15 节点全是一行 text,缺真正研究内容,全量重写)
- **0.2.8** — 补回 0.2.6 丢失的 RELATE_CHECKPOINT_INTERVAL_SECS=60(0.2.6 改 env 块时覆盖丢键,checkpoint 定时停摆,实弹发现:WAL 写入但 checkpoint_lsn 不前进);env 块三键齐:SNAPSHOT_FORMAT/BODY_PROPERTIES/CHECKPOINT_INTERVAL
- **0.2.7** — 研究文档章节结构:env RELATE_MARKDOWN_BODY_PROPERTIES 升 `text;Pitfall=text,fix`(有序属性表语法,官方 obsidian-vault 文档实锤:首属性落正文,后续各渲染为 `## <属性>` 节,Obsidian 大纲可导航)——Pitfall 的 fix 从 frontmatter 提升为 `## fix` 章节;graph/research 两 skill 纪律同步
- **0.2.6** — markdown 笔记正文落盘修复:RELATE_MARKDOWN_BODY_PROPERTIES=text 进 MCP env(serve 面无该旗标,env 形实弹验证 text 属性落正文段);key 属性纪律入册——节点必须带 name(markdown 模式 key=文件名,缺 name 引擎乱选,实测 Pitfall 拿 fix 当文件名);旧库重置(0.2.5 前数据无正文无 key,重建)
- **0.2.5** — 修 CONNECTION_CLOSED 根因二:--checkpoint-interval-secs 也不是 serve 旗标(与上轮 --markdown-body-properties 同型错误:CLI 查询面旗标误入 serve 注册;0.2.2-0.2.4 三版带病)——checkpoint 定时改 env 形 RELATE_CHECKPOINT_INTERVAL_SECS=60(MCP env 字段);serve 注册形已逐旗实弹验证
- **0.2.4** — 图操作唯一面 = MCP:两 skill 全部示例从 CLI 形改为 write_cypher/read_cypher 形;CLI 降为离线兜底(库被 MCP 持锁,会话内开 CLI 必撞 storage locked)
- **0.2.3** — 图库独立目录形:.graph/ 下每类图一个独立 relate store(mdgraph MCP 改挂 .graph/research/ 研究文档库;以后新图结构文档各起独立目录+各自 serve),label 词汇表/checkpoint/ignore 策略按库独立
- **0.2.2** — MCP serve 加 --checkpoint-interval-secs 60:markdown 笔记每分钟落盘(否则长驻 serve 的笔记文件只在进程退出时写——研究文档用途的实盘发现);WAL 始终 durable,笔记视图滞后 ≤60s
- **0.2.1** — 归档规约严格化:.graph/ 四级路径(label/name 双段=节点唯一地址,kebab-case,引擎区不手编辑,入图校验=错位即丢失);research 产物落位=按需调研研究文档(requirement/repo/pitfall/finding 四 label),不按 skill 加层
- **0.2.0** — graph skill 分功能第一件:research skill(需求调研→图文档,需求为根,gh 三层搜先例沉淀六边词汇表)+ 四种图结构语义层(有根有序树/有向无环图/有向有环图/有根无序树)——边语义定形状,树形=汇报序、DAG=依赖闭包、环=互指对偶、无序树=归类桶;graph skill 建模套路升级为四结构选型表
- **0.1.4** — MCP server 名定形:mdgraph(markdown 图,工具全名 mcp__plugin_harness-graph_mdgraph__*;说存储形态,与插件名和工具名零重复)
- **0.1.3** — MCP command 用绝对路径(C:/Users/ray/AppData/Local/Programs/relate/relate.exe):CC 的 node spawn 裸名走进程 env PATH,不继承后注册的用户 PATH 位(node spawn('relate') ENOENT 实证)——stdio MCP 三坑判例第一坑复发
- **0.1.2** — MCP server 名对齐插件名:graph → harness-graph(工具面 mcp__harness-graph__*)
- **0.1.0** — 第一个版本:relate stdio MCP 挂项目根 .graph/(markdown 图存储:节点=笔记/关系=[[wikilink]]/正文=text 属性)+ graph skill(读写形/建模套路/单进程边界);官方 relate v1.7.0 前提,CLI 兜底形
