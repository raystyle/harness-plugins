---
type: Pitfall
name: monitor-lifecycle-boundary
---

症状:起的 monitor 在回复用户后就静默失效，长时监听丢事件。

## 根因

Monitor 工具是会话内观察器，官方二进制明文:monitor 只在 agent 工作期间可靠——回复后随时可能停(通常一分钟内)，下次用户消息才被告知。它不是常驻进程，生命周期锚在会话工作态上。

## fix

一次性完成等待用 run_in_background(推送通知);已知终点的逐事件用 monitor(脚本发行后退出);真正的长时无人值守监听用引擎会话形(iii grok::start/常驻脚本)，不起 monitor。

## 复发

所有「把 monitor 当守护进程用」的场景——它有事件数反压力(过多自动停)和生命周期双约束。
