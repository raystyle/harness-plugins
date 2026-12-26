---
type: Requirement
created: 2026-12-26
name: relate-multi-db-mcp
status: decided
title: relate 多库管理与 MCP 单库边界
---

relate 多库与 MCP 的支持面实锤:一个 MCP serve = 一个 Database,目录多子库的正解是多 serve 实例。

## 方法

官方文档(cli-flags/mcp spec/storage-formats)+ 源码(use_target.rs)+ issue 搜索 + 双库实弹测试。

## 构成

官方文档四面(cli-flags.md 单 --database 旗标/mcp spec.md McpServer::new(db) 单库绑定/storage-formats.md 单进程红线/use_target.rs USE 语法边界)+ issue 搜索(无多库 roadmap)+ 双库实弹测试(子库各开各的互不干扰;根目录嵌套库被拒 open refuses nested database identity)。

## 裁决

relate 不支持「一个 MCP serve 管一个目录下的多个子库」:①MCP spec 实锤 McpServer::new(db: Database) 单库绑定,serve 是长驻进程锁单库;②USE graph.byName 是 catalog 虚拟图(graph 元数据),不是多库路由;③无多库 roadmap issue。但「目录形式多库」在文件层完全支持:目录下每子库独立 vault(各自 .relate/ sidecar 与锁),各挂一个 MCP serve 实例(mdflow 模式)即正解——嵌套防护可靠(对父目录开 serve 会拒绝)。
