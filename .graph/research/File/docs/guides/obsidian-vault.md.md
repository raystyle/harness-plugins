---
type: File
name: docs/guides/obsidian-vault.md
---

relate 官方 Obsidian vault 指南——markdown 图库语义的权威文档。

## 机制

核心语义:①label = 顶层文件夹,name = 文件名(节点地址 = Label/name);②checkpoint 才写 .md(WAL 始终 durable);③index.md/log.md 是引擎再生视图;④body 属性表 = 有序属性表:text;Pitfall=text,fix 语法,首属性落 prose,后续各成 ## 节,Label=list 按标签覆写;⑤配置记在 .relate/manifest.json,只在变更时传 env;⑥relate.yaml folder.exclude 声明不进图的文件(防仓 README 被 :Vault 节点化误删)。

## 角色

本仓踩坑复盘的镜鉴:0.2.6 只配 text 无章节(此页明确写了多段语法)、0.2.7 补语法、0.2.8 补 checkpoint 键——文档都在,读得不细。现在 0.3.0 章节表即从此页语法。
