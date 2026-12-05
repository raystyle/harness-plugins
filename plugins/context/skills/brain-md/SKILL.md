---
name: brain-md
description: Second-brain vault (brain.md MCP on lan-linux2:3000) for project-management and knowledge notes — PRDs, plans, decisions (decision-NNNN), research, tracking, cross-project experience — as Markdown with git audit, search and bidirectional wikilinks. Use when the user says 记笔记、写进大脑、第二大脑、vault、笔记仓、查笔记、写回 vault、复盘一下、沉淀经验、总结经验, when md-guard denies an Edit/Write on a non-whitelist .md (the deny reason points here), when starting a requirement that will span sessions (search vault first), or when any project-management content (PRD/plan/research/tracking) or directional decision should be persisted. Do not use for single-repo working state (.claude/memory) or in-repo compliance docs (README/CHANGELOG/CLAUDE.md whitelist).
---

# brain-md — 第二大脑 vault(brain.md MCP)

brain.md = Obsidian 兼容 .md 知识仓 + MCP 工具面 + git autocommit 审计。一个实例多项目共享(vault A 形:每项目一个子文件夹树,跨项目 wikilink),部署真源在 [herdr-ccoe](https://github.com/raystyle/herdr-ccoe) `ccoe_cli/infra/brain/`。MCP 注册在 mcps 插件(`brain-md`,远程 http)。

## 何时写、何时查

**写**(触发面):

- 需求进入且措辞超过一句、要跨会话存活 → 先落 vault 再动代码
- md-guard deny 非白名单 .md → reason 指路这里,不是换路径硬写
- 决策点出现(选型/否决)→ decision 笔记(evo:adr 第 5 步)
- 战役收尾(部署判例/研究结论)→ 固化防丢

**查**(触发面):

- 接任何需求先 `search_notes` 查同域既有结论(adr skill 第 2 步已含)
- 部署/配置/运维操作前查 vault 判例
- 跨仓复用经验时按 project 标签 + 主题词检索

## 三分归宿

| 内容 | 归宿 | 判据 |
|---|---|---|
| 项目知识/研究结论/计划/PRD/追踪/跨项目经验 | **vault(brain-md)** | 跨会话跨项目存活,值得被搜到 |
| 方向性决策(为什么这么设计) | **vault 决策笔记** `decisions/decision-NNNN.md` | rejected 也入册;refine 回验"后果"节 |
| 单仓工作态(判例/进行中) | `.claude/memory` | 仓内私事,session 探测面 |

## 目录归档(vault A 形,按类型分子目录)

`<项目名>/` 下五个类型子目录:

- `decisions/` 决策笔记 decision-NNNN.md(frontmatter adr/status;正文背景/决策/备选/后果四节,rejected 也入册)
- `prds/` 需求文档 prd-<slug>.md
- `plans/` 计划 plan-<slug>.md(flow 拆解的产物面)
- `research/` 研究结论 research-<slug>.md(先例研究产出)
- `journal/` 追踪/复盘 journal-<date>.md(战役级)

新项目首次写入即建子文件夹;`list_notes(folder)` 先确认既有结构再落笔。文件名纯 ASCII kebab-case(中文进 frontmatter title,防编码坑);frontmatter 必带 `project` + `status`。类型归属不清时归 `research/`(知识面默认),宁入默认不散根。

## 搜索与双链

**搜**(三层递进):

- `search_notes({query, scope})` 全文检索——`scope` 可限定文件夹(`"harness-plugins"` 或数组),优先用 scope 缩噪
- `list_tags` → 按 tag 面(如 `decision` 族 17 条)定位类型全集
- `list_notes({folder})` 目录清点(纯结构,无评分)

**双链**(wikilink 自动反向):

- 写入时正文嵌 `[[<项目>/<子目录>/<笔记名>]]`(不带 .md),引擎自动建反向索引
- `get_backlinks({path})` 查"谁引用了我"——写决策笔记前先查 backlinks,防重复立册
- `graph_view({center, depth})` 以某笔记为心看 1-3 跳关联网;孤岛用 `find_orphans` 清点
- 跨项目经验互指是 vault 的核心价值:同域知识在他项目有先例时必 wikilink

## 工具面(18 个,server instructions 自带规程)

常用:读 `list_notes` / `read_note` / `search_notes` / `get_backlinks`;写 `write_note`(path+content;改已有带 `base_revision` 防覆写) / `append_note`;组织 `graph_view` / `find_orphans` / `weekly_digest`;任务 `get_tasks`。RAG 系(`similar_notes`/`find_related`/`context_for_query`/`semantic_outline`)默认关——需 Settings→AI/RAG 开启。

## 写入纪律

- **非 ASCII 一律走 MCP 工具通道**:Windows bash curl 直发会 GBK 有损转换,落盘 U+FFFD 不可逆
- 写后 git 自动归因(15s 防抖,Changed-by trailer);History 面板可回滚单 agent 变更
- **无删除工具是设计**:agent 面只写不删;确要删走 Web UI 或 REST(进 trash 可恢复)

## 维护锚

- 版本 v0.9.0;工具面变化(18→N)时同步本 skill 清单
- bus factor=1(上游单人项目)——逃生判例:数据是纯 .md + git,项目死了 cat 也能读,迁移即拷目录

## 边界

- 单仓工作态 → memory;决策留档 → vault decisions/;本 skill 管跨项目知识
- 上游:[brain-md 项目](https://github.com/darvesh/brain-md);运维(部署/备份/Host 头门/ALLOWED_HOSTS)归 herdr-ccoe
- evo 循环的决策留档面:adr skill 第 5 步落 decisions/;流程编排状态门走 harness-call flow,内容零 db
