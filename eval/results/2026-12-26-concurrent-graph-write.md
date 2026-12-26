# concurrent-graph-write 实测结果(2026-12-26)

## 设置
6 Task(t1..t6)双并行线:t1→t2→t3(A 线)与 t1→t4→t5(B 线),t6 收尾挂两线;
单条消息并行派出 2 个 general-purpose 子代理(A/B),各自直接 flow MCP 写图状态。

## 结果:PASS

| 断言 | 期望 | 实测 |
|---|---|---|
| 并发写无冲突 | 两代理同库并发写,无 write-write conflict | ✓ 无报错 |
| t2/t3(A 线) | done + done_by=flow-eval-a | ✓ |
| t4/t5(B 线) | done + done_by=flow-eval-b | ✓ |
| 越界保护 | A 不碰 t4/t5/t6,B 不碰 t2/t3/t6 | ✓ 双方自报并图实证 |
| t6 主会话收尾 | done + done_by=main-session | ✓ |
| NEXT 边 | 6 条 | ✓ |

耗时:A 线 11.8s、B 线 9.0s(并行,总墙钟 ~12s);各 10/9 次工具调用。

## 附带发现(坑,已记)
- **rm -rf .flow 清库无效**:MCP serve 进程持库句柄,删目录后 checkpoint 把内存态写回——旧数据复活混入。
  正确清库:重启会话(serve 退)再删,或 `MATCH (n) DETACH DELETE n`(走 MCP)。

## 结论
图=共享黑板 + relate 单进程多客户端 = 子代理并发写图安全成立,并发编排架构实证通过。
