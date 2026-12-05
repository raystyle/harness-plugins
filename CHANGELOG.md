# Changelog

本仓五插件独立升版;升版纪律见 [README](README.md#升版纪律)。日期均为 2026-12-02(建仓日)。

## config

- **0.5.3** — hint 配置体系框架:分层深合并(插件层+用户层),Rust 内嵌副本删除;skill_hints 被动触发面(6 初始规则,遥测审计定期改进)

- **0.5.2** — overcast gov 役三修:markdown_links 目录形兜底/term_rules banned 别名/version_documented evo.json manifest 形

- **0.5.1** — CLI 帮助面:help/--help/-h + version/-V + 未知命令 exit 2 带提示;hook 名单提示

- **0.5.0** — session-archive hook 退役(CC 原生 transcript+遥测替代);lint 六面→五面

- **0.4.9** — runtimes.json 探测清单去 ctxs

- **0.4.8** — CC 原生遥测配置内置:plugin.json env 预设(开关+三内容闸+endpoint 环境变量覆盖形);全生命周期遥测零手工配置

- **0.4.7** — version 单源化:marketplace 条目删 version(官方形),release 四面退三面,plugin_parity 门简化(描述单对账)

- **0.4.6** — flow 收轮门程序验:全绿收轮前自动跑 lint,门红拒收轮(agent 报完成不算)

- **0.4.5** — relations 新 kind code_anchor:验收形态=ast-grep 结构锚,需求→代码映射机械验(audit 缺口①闭环;外部门缺位警不阻门)

- **0.4.4** — MCP 健康探测(3 server 握手探针,SessionStart 点名,auth 头判例)+ telemetry 错误出口测试(补 2);audit run28 缺口④⑤闭环

- **0.4.3** — hint 规则配置化 hints.json(uv 词表/文案、shell legacy/hint、ps_cmdlets、comment_noise_words;插件包带+部署位覆盖;判定逻辑留引擎)

- **0.4.2** — flow-guard hook:流程期文件边界(节点 write glob 外 deny);六流程模板升对象形;evo-governance 规则块补流程边界/参照门槛/检索合规三面

- **0.4.1** — comment-hint hook(PostToolUse Edit|Write|MultiEdit:注释历史轨迹噪音提示);flows.db 迁 .claude/;.adrs 目录退役

- **0.4.0** — adr 命令面退役(内容迁 brain-md vault,流程编排留 flow;main 分支/lib 模块/governance②面/adr_structure 声明全清;deny reason 指路 vault)

- **0.3.38** — md_governance glob 形判例入档:目录段精确匹配(tools ≠ tools/**)、README 多实例前缀形(herdr-ccoe 狗粮);测试固化

- **0.3.37** — md-guard PreToolUse 编辑时点门 + relations md_governance lint 时点门(同源 .claude/evo.json 声明;allow glob/exclude 两层;无声明仓 no-op;deny 形先例)

- **0.3.36** — tool-hint-post 成功面新增 powershell→pwsh 提示(python uv 提示让位壳级)

- **0.3.35** — tool-hint 更名 tool-hint-fail(用户裁定:失败面命名对齐语义;PostToolUseFailure 注册/dispatch/README/setup 同轮;无兼容别名,parity 门把守)

- **0.3.34** — tool-hint-post 新 hook:PostToolUse python 面成功即提示(不只失败);死别名清理(bash-hint/tool-fix);hook_dispatch_parity 门(注册×实现双向对账,死代码门)

- **0.3.33** — statusline LSP 显示语言名(pwsh/golang/markdown/rust/python/typescript),键名保持原命令名

- **0.3.32** — tool-hint 新面:python/pip 失败且无 uv 时提示 uv-tool skill(单文件 PEP 723 道);词边界判定抽 has_word 复用

- **0.3.31** — runtime-detect 环境快照面:目录型变量指向已删目录开工点名(ohmyenv 退役快照漂移判例)

- **0.3.30** — hook 定名 tool-hint(用户裁定;原 tool-fix/bash-hint 兼容);uv\python PATH 段补注册

- **0.3.29** — tool-hint 更名(bash-hint→通用工具面;WebFetch/WebSearch 失败提示改走 search-fetch)+ CARGO_HOME/RUSTUP_HOME 进用户 env

- **0.3.28** — LSP 键名修正:PSES 用本名(PowerShellEditorServices,非宿主壳 pwsh);PSES_HOME 装位变量补

- **0.3.27** — LSP 键名改命令原始名(rumdl/pwsh/ty/typescript-language-server;markdown-lsp 等别名退役)

- **0.3.26** — bash-hint 补 pwsh 优先提示(powershell=legacy);setup 附属检测补 herdr 两件(官方安装道);runtimes 清单补 hc/herdr-app

- **0.3.25** — 预投放二进制发布链:drop-binary.sh(本平台投放进插件包)+ setup 按 triple 探测(缓存形免 cargo 走通,crate 缺位降级非致命)

- **0.3.24** — 操作数据项目化(ADR-0006):runlog/版本缓存/哨兵/gitinfo 缓存迁 <项目根>/.claude/state;project_root 原子定位(定位失败零写入+stderr,HOME 误判修)

- **0.3.23** — flow 子命令:DAG 状态任务控制(sqlite 状态 + evo.json 模板 + deps 强制门)+ adr edit --body 修复

- **0.3.22** — hook 遥测 span 带 ok/err 属性 + statusline.render 降采样(10min/会话)

- **0.3.21** — term_rules 例外语义修复(空例外=必违例)+ 文风门扩容(黑话/清嗓/出处后缀)+ collect_globs 字面文件支持

- **0.3.20** — plugin_mcp_parity 归属门 + alint PATH 修复

- **0.3.19** — release README 面:表头'版本'列定位优先 + 内容锚退路(双条件;重复数字列/列序变体/尾列三态实测)

- **0.3.18** — release README 面改内容锚点(旧版本号定格,列序无关)——refine 先例对照轮:列计数在加列/换序表格错位,先例 bump 脚本族按内容锚定

- **0.3.17** — runtime-detect 补 alint/gh-mcp 探测与健康指导;setup 第7节附属工具检测指导;修 target-dir 与产物路径两 bug;release 重发部署位

- **0.3.16** — release 子命令:版本 bump 四面同步(plugin.json/marketplace/README 表/CHANGELOG),吸收 alirezarezvani/claude-skills bump_plugin_versions 范式;自省轮产出(手工搬运 24 次×3 面的最大重复劳动面)

- **0.3.15** — lint 治理面:adr_governance(消融物残留扫描 + 治理 ADR 关联检查,mcp2cli 先红后绿三发现全真);doc_gates_echo 词面 OR 形;adr_structure 声明式状态集/节集(中文四态开箱);project_skills_shape 增强(触发语/500 行帽/孤儿 references)

- **0.3.14** — 遥测面 + 命令摊平:OTLP json 手写最小实现(span 一条一发,零 opentelemetry 依赖——先例:短命 CLI 批处理器 5s 超时丢 span,nbari/cron-when 实证);HC_TELEMETRY 三态开关(off/on/auto);fail-open 遥测失败不挂(实测不可达端点 125ms);evo 大命令剔除,trace/graph/lint 直达子命令

- **0.3.13** — adr 子命令:精简 ADR CLI(范式参照 joshrotenberg/adrs v0.13,裁到 skill 搭配面),纯 sqlite 单源(.adrs/adr.db 进 git,正文不落 md——减少文档污染代码仓);九命令(init/new/list/show/edit/search/status/link/export),双向链接事务,编号递增不回收;修 unwrap_or 急切求值 bug(每命令误打 usage)

- **0.3.12** — relations 引擎 +7 类通用吸收系(doc_gates_echo/struct_field_documented/code_symbol_documented/dir_index_parity/hook_shape/project_skills_shape/secret_untracked;pve-mcp system-lint 十查全吸收)

- **0.3.11** — sessions 对账修 CI 假阳性:INDEX 进 git/jsonl 实体不进 → 无实体环境(CI)降为 note 不计红,本机有实体才把门(CI 实抓)

- **0.3.10** — crate 迁仓级 crates/harness-call(工具源码不归档在状态栏目录);evo.rs 938 行分库 trace/graph/lint;lint 增 adr_structure / rules_paths / term_rules 三 relations(ADR 结构门 / rules frontmatter paths 门 / 受控术语门,vulnforge docs-style 范式;term_rules 含 UTF-8 char 边界安全)

- **0.3.9** — 同轮 bump

- **0.3.8** — relations 引擎(五类声明式关系检查:plugin_parity/version_documented/plugin_dir_complete/markdown_links/agent_context)+ alint 外部门(缺位降级);evo.json 进 git;.alint.yml 定制 Claude 体系门;CI SHA 钉 + 最小权限

- **0.3.7** — relations 引擎 + alint 外部门(evo.json lint 声明);CI SHA 钉与最小权限;evo.json 进 git

- **0.3.6** — SKILL 面描述微调

- **0.3.5** — plugin.json 六份 manifest 补 `$schema`;描述规范化

- **0.3.4** — SessionEnd(session-archive)注册面迁回 plugin.json(`${CLAUDE_PLUGIN_ROOT}` 形,先例:anthropics 插件面注册);setup 撤全局 settings 接线;evo 工具三修复(trace 缺时间戳 panic / --limit 两 token 形失效 / graph deps 路径前缀误命中)

- **0.3.3** — MD044 受控词表 + rumdl 结构门禁

- **0.3.0–0.3.2** — Rust 单二进制 harness-call 接管 statusline + 四 hook;第六 LSP(markdown/rumdl);evo 工具首发

## context

- **0.4.17** — ctxs 残留引用清理(search-fetch 边界/降级道改遥测指路)

- **0.4.16** — brain-md 触发语补复盘/沉淀/总结经验(eval 二轮自评缺口);decisions/ 条目补四节结构明文

- **0.4.15** — brain-md skill 补 evals.json(4 用例:写入纪律/搜索三层/决策三分归宿/md-guard 指路)——子 agent eval 试点抓到的缺口,26/26 全齐

- **0.4.14** — ctxs 消融:对话历史与意图分析全走 OpenObserve 遥测(CC 原生 logs 面 TOOL_DETAILS);llm 网关转向原生 API 请求遥测(ccoe 同步)

- **0.4.13** — brainmd skill 更名 brain-md(工具面 kebab-case 归正,MCP server 名对齐)

- **0.4.12** — brainmd skill 补触发面(何时写/何时查)、目录归档(类型子目录 decisions/prds/plans/research/journal)、搜索三层(search scope→tags→list)、双链实弹判例(wikilink→backlinks→graph_view)

- **0.4.11** — brainmd skill:三分归宿表升 vault 为项目管理正位(PRD/计划/决策/研究/追踪);description 触发面扩项目管理内容

- **0.4.10** — brainmd skill:第二大脑 vault 使用面(三分归宿 vault/memory/adr、18 工具、写入纪律、RAG 默认关、逃生判例);harness-plugins 子文件夹实弹建仓验证

- **0.4.9** — search-fetch 主流程立骨:Bing 搜索→筛→batch_fetch 首扫(maxLength 收小)→分析→startIndex 深读接力;量判据 + evals 9 例;端到端实弹验证

- **0.4.8** — search-fetch 双命令面并立:选形判据表(六场景)、MCP 分页/截块/一次性 worker 判例、组合流跨形、evals 扩 8 例(CLI/MCP 双面);全条目实弹验证

- **0.4.7** — search-fetch 命令面记 MCP 形(选形判据 CLI vs MCP 六工具)+ mcps 注册 servo-fetch stdio 指回

- **0.4.6** — search-fetch 高级用法面:--schema 结构化/crawl 控界/--visibility 兜底/退出码 sysexits 表/懒加载判例(先例研究吸收:上游 CLI 参考+官方 skill)

- **0.4.5** — search-fetch 增 JS 片段库 references/js-snippets.md(诊断探针+正文自提取+关墙+懒加载大视口+cookie 接力;含 --js 语义边界与难抓站判例)

- **0.4.4** — search-fetch/gh-research 圈数字清理

- **0.4.3** — 先例研究三道分工:gh-research(GitHub 主干)+ search-fetch(Web 道)+ 本机实证道;双 skill 互指

- **0.4.2** — ctxs/gh-research 补 evals + SKILL 全 md LF 化

- **0.4.0** — search-fetch skill:bing 搜索(JS ETL 提链接)+ 网页抓取(servo-fetch 本地引擎)

- **0.3.9** — ctxs 超时排障判例(直连 1.5s 实测/9443 mTLS 常态告警/schannel 假 000)

- **0.3.8** — ctxs 补 ClickHouse 全文检索实测判例(大小写敏感/子串匹配/多词 OR/自会话回显)

- **0.3.7** — README 环境变量重复节并入客户端配置;README 表链接修正

- **0.3.6** — 收录 gh-mcp 官方 gh-research skill(逐字,SKILL.md + reference.md):十一工具先例研究工作流

- **0.3.5** — openobserve 遥测查询 MCP 迁往 dev 插件(遥测面归 dev);context 专注 gh-mcp

- **0.3.4** — 同轮 bump

- **0.3.2** — ctxs SKILL 重写(任务导向标题/首段);README 补 gh-mcp graph 三件套用法

- **0.3.1** — 描述规范化;README 补 MCP 客户端配置与服务端部署说明

- **0.3.0** — 双远程 MCP:gh-mcp + openobserve

## herdr

- **0.4.0** — herdr-chat 并入 herdr-core(手册+交流配方合一,触发面归一;六 evals 合并)

- **0.3.3** — herdr-chat 五原语改四原语,ctxs 退役注记(历史检索走遥测)

- **0.3.2** — herdr-ops 布局层级 ASCII 框线换缩进列表

- **0.3.1** — herdr-ops 布局层级 ASCII 框线图换缩进列表

- **0.3.0** — 官方收录件补 evals(路由语义)+ md LF 化

- **0.2.9** — herdr-chat 先看后起铁律:hc ls 复用在线 agent 优先(判例:五台远程一次性全清+已有工作台被闲置)

- **0.2.8** — herdr-chat 落 agent-primitives 工作台:五原语频道/交付实体 + streams append 群聊判据(实测 lan-ubuntu 闭环)+ ctxs 超时排障判例(context 0.3.9)

- **0.2.7** — 三 skill 重组:herdr-ops(工作台布局)/herdr-chat(agent 交流+streams 群聊频道)/herdr-dev(mods+layout);views-dev 并入 herdr-dev

- **0.2.6** — window-ops skill:窗口原语(空间/tab/窗格/子窗口浮层/窗口树)命令与成树条件沉淀

- **0.2.5** — herdr-app/herdr-core 刷新到官方最新手册逐字(旧摘缺 agent.select/worktrees/checking 守卫等 12+ 行);

- **0.2.4** — 同轮 bump

- **0.2.3** — 描述同步

- **0.2.2** — views-dev SKILL:删内嵌 sync.sh(与随包 views_sync.py 双装机,且绕过预检红线);术语规范化(数据道→数据层等)

- **0.2.1** — 描述规范化

- **0.2.0** — herdr-core / herdr-app 官方 SKILL 收录 + views-dev

## share

- **0.1.8** — README ctxs 退役同步

- **0.1.7** — 四 skill 补 evals

- **0.1.6** — ports spec 格式措辞统一

- **0.1.5** — pipes/ports 边界重复行去重;四 skill 示例命令实弹校验过

- **0.1.4** — 术语门修复(旧词面→规范文件清单)

- **0.1.2** — 四 SKILL 重写:标题/首段任务导向,删沿革元数据;命令/约定/示例/边界分节

- **0.1.1** — 描述规范化

- **0.1.0** — 四域原语首发

## evo

- **0.3.1** — gov/refine/spec session 面退役同步(trace 指 CC 原生路径)

- **0.3.0** — 子agent四角色(agents/)+skill-eval工作流(workflows/)+流程skill执行器分派表

- **0.2.14** — spec SKILL 补全节增先例对照先行(gh-mcp 检索同域规则纪律;eval #4 偏差修)

- **0.2.13** — adr skill 补裁判/选手分离节(子 agent 执行+worktree 隔离+只读验证);规则块新增两条

- **0.2.12** — 引用面同步 brain-md(skill 名归正)

- **0.2.11** — skill 首节业界对照行去出处引用(纯词源行)

- **0.2.10** — 四 skill 首节加业界同类词源行(adr=RFC/refine=Refactoring/spec=SDD/gov=Governance);flow 节点 record 更名 decision(业界词汇对齐)

- **0.2.9** — 四 skill 决策留档面改指 vault 决策笔记(decision-NNNN + frontmatter adr/status);.reference 检索改 gh-mcp 正道

- **0.2.8** — 全 skill 圈数字清理(①→编号列表),spec 流程图换单行

- **0.2.7** — spec SKILL ASCII 框图换单行流程(判例 evo 0.1.2 补漏)

- **0.2.6** — 文档命令形修正:SKILL 内 harness-call evo lint/graph/trace 旧形改摊平形

- **0.2.5** — adr ②B 深度分析补 Web 道/实证道引用(三道分工)

- **0.2.4** — adr 深度分析步(坑史/演进/graph 三线)+ 四 skill flow 接线

- **0.2.3** — gov/README 文风清理(出处后缀禁令落地)

- **0.2.2** — 循环启动器落位:adr=内圈发令(需求落地即转);gov=外圈(治理铺路首次点火);spec=回验节拍(paths 触碰/纠正再现/周期 30 天);README 循环图升级

## dev

- **0.10.4** — lint/ship 五面同步

- **0.10.3** — runtime-audit 四原语同步

- **0.10.2** — tlm bug/性能瓶颈分析技巧面(hook 错误率聚合/错误签名时序/p99 分位/burn rate)+evals 双补

- **0.10.1** — audit/ship SKILL 执行器分派表

- **0.10.0** — audit evals #1 六面→七面修正(混沌面入 eval;批量 eval 实测发现)

- **0.9.9** — tlm 重定位:OpenObserve 开发接入指南(SDK 选型/配置/接入/分析);触发语扩'遥测怎么接/SDK 配置'向;三信号分形节

- **0.9.8** — tlm 程序化分析道:mcp2cli 绑定 openobserve(cc_telemetry org),invoke --args-json 嵌套形,structuredContent 提取;RSI 量化/loop AB 查询样例

- **0.9.7** — tlm query-tools 二判:MCP SearchSQL 吞 type 参数恒路由 logs(traces 检索走 REST URL 参数道);ingest 三坑(retention/单位/压实延迟)入档;GetLatestTraces 退役

- **0.9.6** — audit skill:四语言工具对照 references/ + 遥测混沌集成(注入留痕,SearchSQL 对拍)

- **0.9.5** — audit skill:测试评估七覆盖面(代码/输入输出/需求/正负/错误枚举/未知分类/混沌故障注入),缺口修复清单产出

- **0.9.4** — ship skill 去先例引用括注

- **0.9.3** — ship skill 补业界词源行(Release Readiness/Preflight Gate)

- **0.9.2** — runtime/tlm 圈数字清理(标题改数字编号)

- **0.9.1** — 描述去 openobserve-mcp 重复注册表述(注册归 mcps 插件单处);README 布局节对齐实际目录

- **0.9.0** — runtime skill 补遮蔽判例:~/.local/bin 旧副本遮新装位(mac codex/kimi/pi、linux grok)修法与版本验证铁律

- **0.8.9** — uv-tool skill 术语门违例两处修正(出处后缀禁令)

- **0.8.8** — uv-tool skill 新增:uv 单文件脚本工具(PEP 723)——三步快捷道 + 功能域顶库配伍表 + 七条坑门(镜像烤入/无锁漂移/脚本环境缓存) + evals×5

- **0.8.7** — 文档命令形修正:README 与 lint SKILL 内 evo 前缀旧形改摊平形

- **0.8.6** — runtime skill:LAN 四端实装判例(grok 双壳/dotnet install.sh/npm 权限/bun 慢链)

- **0.8.5** — SKILL LF 化

- **0.8.4** — runtime skill:脚本体系三件(doctor audit / bootstrap 安装 / 升级策略);LAN 三端差异化实测

- **0.8.3** — mcp2cli skill 归位修复(误删恢复;SKILL 宿主=dev)

- **0.8.2** — runtime skill:bootstrap 部署脚本双平台(Windows ps1 + Linux/macOS bash,镜像面 rsproxy/goproxy/npmmirror/tuna)+ pwsh 优先双壳策略 + agent CLI 族节

- **0.8.1** — runtime skill:本机运行时深度审计(winget 前置 + 五面 + 批准制清理 + 验证闭环);flow runtime 模板接线

- **0.8.0** — ship skill:封版检测五门聚合 + flow DAG 接线(ADR-0004/0005)

- **0.7.1** — evo 循环件(loop×graph)重写:spec loop 闭环节拍/graph 规则即边;adr/refine 补验证锚

- **0.7.0** — gov 迁往 evo 插件;收缩为运维三件(lint/tlm/mcp2cli)

- **0.6.0** — 三循环 skill 迁往 evo 插件

- **0.5.0** — 定名:reflect→refine(改进英文缩写),evo→spec(RFC 形);循环 adr→spec→refine→adr;描述按新定位重写

- **0.4.6** — 三 skill 循环成形:adr→evo→reflect→adr 互指与 README 循环图;evo 补先例对照相(写规则前 gh-mcp 搜同域纪律与踩坑线)

- **0.4.5** — evo 补先例对照相:写规则前 gh-mcp 搜同域纪律(search_code 实现线 + search_issues 踩坑线),先例抄注明出处、无先例才自创;持续改进增第三线(先例演化跟)

- **0.4.4** — evo skill 重定义:错误信号养成 → 规则查漏补全(每代码文件对齐 rule;渐进 skill 格式省上下文;历史提交+对话持续改进)

- **0.4.3** — gov 更名(clean→gov,governance 缩写);治理面扩展三节(hook/文档/结构)

- **0.4.2** — 自省轮:tlm references 外移(90→75 行);治理工具面纪律落 .claude/rules/evo-governance.md;plugin_dir_complete 增强(触发语/行帽/孤儿 references,whenever 形)

- **0.4.1** — mcp2cli skill:MCP 服务器原生化 CLI 使用指导(绑定/类型化命令/JSON 信封/CI 模式/profile 覆盖;命令面对拍本机 mcp2cli --help 实抓)

- **0.4.0** — gov skill 恢复并重定义:按插件形态治理项目(用户裁定);带三役判例(herdr-ccoe/pve-mcp/mcp2cli 进行中)、对拍基准指标、INDEX 双形/克隆态坑、guard→permissions.deny 转译表

- **0.3.11** — tlm 查询节补工具优先级表(SearchSQL traces bug 实抓,GetLatestTraces/StreamSchema 优先);自省轮晋级纪律「自己的工具自己走」进 CLAUDE.md(3 corroborations)

- **0.3.10** — tlm skill 实弹验证:补 harness-call 内建遥测节(零 SDK 接入面)+ ingest 校验节(curl 直查形,µs 窗口,retention 坑);evals +1(验证遥测已发上去)

- **0.3.9** — 遥测 skill 更名 openobserve → tlm(telemetry 缩写)

- **0.3.8** — 五 skill 补 evals/evals.json(官方 skill-creator 范式:每 skill 2-3 条真实触发 prompt + 期望行为;能力矩阵先例对照主吸收项)

- **0.3.7** — 自省轮:openobserve 清过时 evo-phase 引用(五 skill 互斥闭环);clippy 6→0 warning(crate)

- **0.3.6** — reflect skill:存量代码自省与先例改进(与 adr 同骨架、起点相反:从已有代码出发,病灶→先例长处不足→差距三档→换新)

- **0.3.5** — adr skill:需求驱动先例实现流程(理解需求 → gh-mcp 三层检索[项目/代码/坑史]→ 坑清单 → 对照先例实现 → 决策留档;参照 pve-mcp precedent + vulnforge adr 双先例)

- **0.3.4** — lint skill:项目合规扫描(目录结构/文件/文档内容),evo lint + alint + rumdl + graph 四道门,修/立规/基线三档裁定 + 先红后绿纪律

- **0.3.3** — evo skill 对齐先例:数字化晋级判据(+5/+3/+2/-2,≥3 晋级)+ 验证回路(下次对照信号不再现)+ 裁定优先级(可机械判定的进 lint,规则只收非机械纪律)

- **0.3.2** — evo skill 重定义:意图轨迹分析(每文件为何改/错在哪)→ 规则覆盖扫描 → 缺规则告警 → 固定格式渐进风格规则养成(rule 即路径域 skill)

- **0.3.1** — skill 更名 telemetry → openobserve(与插件定位同名)

- **0.3.0** — 裁定收敛:evo/clean skill 删除,遥测专精(OTel SDK 部署 + openobserve MCP 使用);evo 工具保留在 config 的 harness-call,项目自持 evo.json

- **0.2.3** — 自持 openobserve 远程 MCP(遥测查询面归 dev)

- **0.2.1** — telemetry 定位修正:生产环境遥测分析改进(线上真实流量 → 修复清单 → 同形查询验证回落),非开发期基准

- **0.2.0** — telemetry 独立成 skill(埋点/查询/分析,对齐 openobserve/claude-code-plugin 范式);evo 删 ⑨遥测相,八相 → 七相

- **0.1.4** — 描述同步两线交叉/业界最优语义

- **0.1.3** — evo SKILL ②③相修正:自省 = 需求理解 + 对话历史(意图线)与 git 修改历史(事实线)交叉;研究 = 按自省结论对标业界最优(选型次序:官方 > 高星活跃 > 标准实现;库优先于自研)

- **0.1.2** — evo SKILL:frontmatter 英式触发形;ASCII 框图换单行流程;术语规范化

- **0.1.1** — 描述规范化

- **0.1.0** — evo 八相进化循环首发

## mcps

- **0.2.1** — brain-md 注册(远程 http,BRAIN_MD_HOST 环境变量形,默认 lan-linux2:3000;agent 第二大脑 vault,SKILL 无宿主——通用 vault 用法)

- **0.2.0** — servo-fetch 本机 stdio MCP 注册(六工具 fetch/batch_fetch/crawl/map/screenshot/execute_js,无凭据;SKILL 归宿 context search-fetch)

- **0.1.1** — openobserve MCP server 改名 openobserve-mcp(工具名与 server 名一致)

## office

- **0.1.1** — SKILL LF 化

## 仓库级(不随插件)
