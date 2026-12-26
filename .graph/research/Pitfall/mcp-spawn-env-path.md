---
type: Pitfall
name: mcp-spawn-env-path
---

症状:新装的 CLI 注册 MCP 报 spawn ENOENT/连接失败;或某 MCP 突然 15 分钟不重连。

## 根因

CC(node) spawn stdio MCP 子进程时,command 用裸名走进程 env PATH 解析——不继承会话启动后注册的用户 PATH 位(如 winget 后装的 CLI:装完不重启 CC = spawn ENOENT)。

第二层:连接失败进 ~/.claude/mcp-needs-auth-cache.json,15 分钟内跳过重连。touch .mcp.json 不破缓存,必须手删 JSON 里对应条目才重试。

## fix

注册面 command 一律绝对路径(如 relate.exe 写 C:/Users/ray/AppData/Local/Programs/relate/relate.exe);失败后删 mcp-needs-auth-cache.json 条目再重启会话。

## 复发

同型变体:任何「装完工具不重启会话就引用」的场景;CLI 旗标误入 serve args(0.2.5/0.2.6 两次)也是同族——注册面与运行面配置错位。
