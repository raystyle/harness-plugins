---
type: Repo
name: questdb/questdb
role: reference
---

questdb 仓 CLAUDE.md 的对立立场:前台+长 timeout,反对后台轮询。

## 定位

时序数据库仓,CLAUDE.md Long-running commands 节。

## 贡献

立场:构建/测试在前台跑,给适配的 timeout(测试类 1 小时也可以)。反对后台+poll(sleep/tail/grep):每次 poll 是一次重发全会话的模型请求,单次长调只用一次请求。并行两任务时在单次 shell 调用里 start + wait。

## 裁定

REJECTED(理由:论据基于「轮询重发会话」的旧成本模型——CC 现在的后台完成是推送通知,不需要轮询;且 600s 硬顶卡死前台路线,长任务根本等不了。但「单次调用内 wait 多任务」技巧可吸收:并行 job 用一条 shell 命令起 + wait,不用多工具调用)。
