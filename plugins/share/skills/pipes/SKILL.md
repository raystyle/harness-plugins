---
name: pipes
description: Send and forward live bytes between machines through listening pipes. Lists pipes, starts a listening pipe that stays resident until closed, stops one, or connects to a remote pipe's stdin and streams bytes through. Use when the user says 管道、字节流、实时字节、转发日志流、连管道、pipe、byte stream、live bytes. Do not use for recorded notifications (use streams send) or finished files (use files).
---

# pipes — 跨机实时字节流转发

把本地进程正在产生的字节(构建日志、tail 输出、任意 stdout)实时转发给另一台机,常用于远程调试时让对方看到日志流。与 streams 的区别:这里传的是无结构字节,不是消息。

## 命令

```bash
pipes ls [host]                 # 管道面清单
pipes start                     # 起本机收听管道,常驻至 close
pipes close <地址或pid>          # 杀进程收档广播
pipes send <addr>               # 连对方管道,stdin 字节直通
```

`send` = 字节写;留痕知会不在本域(归 `streams send`)。

## 示例

```bash
cat x.log | pipes send tcADDR   # 本地日志字节流灌进对方管道
pipes start                     # 起本机收听
```

## 边界

- 旗标全集以 `pipes --llms` 为准(真源在 agent-primitives 仓)
- 旗标全集以 `pipes --llms` 为准(真源在 agent-primitives 仓)
