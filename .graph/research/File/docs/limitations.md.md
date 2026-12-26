---
type: File
name: docs/limitations.md
---

relate 官方限制文档——harness-graph 插件的架构红线来源。

## 机制

①单进程红线:一库一进程。重叠写 = write-write conflict 直接拒绝;跨进程访问必须走 serve(Bolt/HTTP/MCP)——这就是本仓「图操作只走 MCP」的根因:会话内 MCP 持锁时开 CLI 必撞 storage locked。
②256 快照 pin 上限:并发快照引用硬顶。
③markdown 模式多进程 = 文件级各自引擎态:Obsidian 直接编辑 + MCP 查询要错峰。

## 角色

graph skill「MCP 唯一面」纪律的官方依据。
