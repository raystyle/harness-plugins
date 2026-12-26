---
type: Repo
name: relatedb/relate
role: adopted
EXPOSES:
  - "[[File/docs/guides/obsidian-vault.md]]"
  - "[[File/docs/limitations.md]]"
---

嵌入式单进程图数据库(Rust,Neo4j 出品)。harness-graph 插件根基,ADOPTS 裁定。

## 定位

嵌入式单进程图数据库(Rust,Neo4j 出品,v1.7.0)。核心面:①markdown snapshot codec = 文件夹即数据库(节点=笔记,frontmatter=属性,[[wikilink]]=边),Obsidian 直接打开;②serve --mcp stdio 是 MCP 形;③单进程红线:一库一进程,重叠写=write-write conflict;④checkpoint 语义:WAL 始终 durable,.md 在 checkpoint 才写,长驻 serve 需配 RELATE_CHECKPOINT_INTERVAL_SECS。

## 贡献

harness-graph 插件根基:mdgraph MCP 即其 serve 形;markdown 图存储语义(章节属性表/checkpoint/单进程锁)全部来自其官方文档;三坑实证(见 Pitfall 子节点)。

## 裁定

ADOPTS——嵌入式 markdown 图是 graph 插件唯一契合形(无需服务端);本地 fork v1.7.1-daemon(56 独有提交)退役回官方 v1.7.0,安装位 C:/Users/ray/AppData/Local/Programs/relate/relate.exe。
