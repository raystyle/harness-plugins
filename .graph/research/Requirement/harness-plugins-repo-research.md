---
type: Requirement
created: 2026-12-26
name: harness-plugins-repo-research
status: decided
title: 仓自身研究:插件体系与引擎
ADOPTS:
  - target: "[[Repo/relatedb/relate]]"
    why: graph 插件根基
FOUND_IN:
  - target: "[[Repo/Haleclipse/CCometixLine]]"
    why: 状态栏前例研究
  - target: "[[Repo/anthropics/claude-agent-sdk-python]]"
    why: skill 触发评估研究
  - target: "[[Repo/anthropics/claude-code]]"
    why: MCP/状态栏/评估三轮坑位来源
  - target: "[[Repo/anthropics/claude-plugins-official]]"
    why: 插件体系命名与功能划分先例
---

根需求:harness-plugins 仓自身架构调研沉淀——四插件(line/hooks/bus/graph)与 relate/Claude Code 生态先例。本图是有根有序树:需求为根,先例仓居中,坑位收尾。

背景:本仓 2026-12-21..26 走了完整生命周期——8 插件成熟仓 → 渐进精简 → 整仓删除 → 从 v0.1.0 重建为 4 插件最小套件(statusline + hook + iii bus + graph)。本根沉淀这五天实战的全部先例与坑位。

子图构成:六个先例仓(官方插件仓/CCometixLine/claude-code/claude-code-binary/agent-sdk-python/relate[ADOPTS])+ 五个关键文件(两个 relate 文档定架构红线与 markdown 语义,两个 CCometixLine 文件是 SKILL 行的备选架构对照)+ 三坑(MCP spawn PATH/载荷 schema/三套评估分工)。

第二棵树 statusline-goal-cron-display(2026-12-26 后期)是 Goal/Cron 行需求,与本研究共享 claude-code 系节点。

裁决记录:relate 是唯一 ADOPTS(嵌入式 markdown 图 = graph 插件根基);fork v1.7.1-daemon 已退役回官方 v1.7.0。

## 背景

本仓 2026-12-21..26 走了完整生命周期:8 插件成熟仓 → 渐进精简 → 整仓删除 → 从 v0.1.0 重建为 4 插件最小套件(statusline + hook + iii bus + graph)。本根沉淀这五天实战的全部先例与坑位。

## 方法

gh 三层搜(仓库/代码/issue)+ 克隆源码深读 + 官方二进制抽串;relate 语义靠官方文档(obsidian-vault.md/limitations.md)+ 实弹验证。

## 构成

六个先例仓(官方插件仓/CCometixLine/claude-code/claude-code-binary/agent-sdk-python/relate[ADOPTS])+ 五个关键文件 + 三坑(MCP spawn PATH/载荷 schema/三套评估分工)。第二棵树 statusline-goal-cron-display 共享 claude-code 系节点。

## 裁决

relate 是唯一 ADOPTS(嵌入式 markdown 图 = graph 插件根基);fork v1.7.1-daemon 已退役回官方 v1.7.0。
