---
name: brainmd
description: Second-brain vault (brain.md MCP on lan-linux2:3000) for project-management and knowledge notes — PRDs, plans, decisions (decision-NNNN), research, tracking, cross-project experience — as Markdown with git audit and wikilinks. Use when the user says 记笔记、写进大脑、第二大脑、vault、笔记仓、查笔记、写回 vault, when md-guard denies an Edit/Write on a non-whitelist .md (the deny reason points here), or when any project-management content (PRD/plan/research/tracking) or directional decision should be persisted. Do not use for single-repo working state (.claude/memory) or in-repo compliance docs (README/CHANGELOG/CLAUDE.md whitelist).
---

# brainmd — 第二大脑 vault(brain.md MCP)

brain.md = Obsidian 兼容 .md 知识仓 + MCP 工具面 + git autocommit 审计。一个实例多项目共享(vault A 形:每项目一个子文件夹,跨项目 wikilink),部署真源在 [herdr-ccoe](https://github.com/raystyle/herdr-ccoe) `ccoe_cli/infra/brain/`。MCP 注册在 mcps 插件(`brain-md`,远程 http)。

## 何时写 vault(三分归宿)

| 内容 | 归宿 | 判据 |
|---|---|---|
| 项目知识/研究结论/计划/PRD/追踪/跨项目经验 | **vault(brainmd)** | 要跨会话跨项目存活,值得被搜到 |
| 方向性决策(为什么这么设计) | **vault 决策笔记** `<项目>/decision-NNNN.md`(frontmatter adr/status) | rejected 也入册;refine 回验"后果"节 |
| 单仓工作态(判例/进行中) | `.claude/memory` | 仓内私事,session 探测面 |

md-guard deny 一条非白名单 .md 的 Edit 时,reason 会指路这里——那是"该写 vault 了"的信号,不是让你换路径硬写。

## 工具面(18 个,server instructions 自带规程)

常用:读 `list_notes`(按 folder)/ `read_note` / `search_notes` / `get_backlinks`;写 `write_note`(path+content;改已有笔记带 `base_revision` 防覆写) / `append_note`;组织 `graph_view` / `find_orphans` / `weekly_digest`;任务 `get_tasks`。RAG 系(`similar_notes`/`find_related`/`context_for_query`/`semantic_outline`)默认关——需 Settings→AI/RAG 开启(默认 WASM bge-small 英文,多语言指 Ollama embeddinggemma)。

## 写入纪律

- **路径形**:`<项目名>/kebab-case.md`(如 `harness-plugins/md-guard-design.md`);新项目首次写入即建子文件夹——list_notes 确认无既有文件夹再建
- frontmatter 带 `project` 标签;正文用 wikilink `[[他项目/笔记]]` 跨项目连接
- **非 ASCII 一律走 MCP 工具通道**:Windows bash curl 直发会 GBK 有损转换,落盘 U+FFFD 不可逆
- 写后 git 自动归因(15s 防抖,Changed-by trailer);History 面板可回滚单 agent 变更
- **无删除工具是设计**:agent 面只写不删;确要删走 Web UI 或 REST(进 trash 可恢复)

## 维护锚

- 版本 v0.9.0;工具面变化(18→N)时同步本 skill 清单
- bus factor=1(上游单人项目)——逃生判例:数据是纯 .md + git,项目死了 cat 也能读,迁移即拷目录

## 边界

- 单仓工作态 → memory;决策留档 → adr;本 skill 管跨项目知识
- 上游:[brain-md 项目](https://github.com/darvesh/brain-md);运维(部署/备份/Host 头门/ALLOWED_HOSTS)归 herdr-ccoe
- evo 循环的决策留档面:adr skill 第 5 步落这里(decision-NNNN 笔记);流程编排状态门走 harness-call flow,内容零 db
