# eval — 实测评估(真实会话,非沙箱)

真实 MCP + 真实子代理 + 程序化断言图库终态。plugin eval 的沙箱起不了真 relate serve(实测:mcp_servers=[]),所以这里走实测路线:每个评估是一个可直接跑的脚本/清单,在真机上跑完断言图数据,不进 CI(CI 只做编译与插件校验)。

## 评估清单

| 评估 | 面 | 跑法 |
|---|---|---|
| concurrent-graph-write | **并发编排硬测试**:两子代理同时写 flow 图,断言节点/边/状态一致 | 会话内:`/flow-eval-concurrent` 清单(见下) |
| flow-full-loop | flow 全链路(建图→执行→回连→收流程) | 会话内走一次 flow skill,断言 `.flow/` 终态 |
| research-orchestration | researcher 代理默认编排(建根→沉淀→收根) | 会话内走一次 research skill,断言 `.research/` 终态 |
| rule-engine | harness-core hook 规则(deny/hint/once/rewrite) | `cargo test`(14 用例)+ 管道实测脚本 |
| statusline | 状态栏各行渲染 | 管道喂载荷,断言行输出 |

## concurrent-graph-write(核心:并发正确性)

前置:空 flow 库(先删 `.flow/` 重建)。步骤:

1. 主会话建图:6 个 Task(t1..t6),NEXT 链 t1→t2→t3 与 t1→t4→t5 两条并行线,t6 收尾挂 t3,t5
2. TaskCreate 6 个对应 CC 任务(并行块)
3. **单条消息并行派出 2 个 general-purpose 子代理**:A 代理做 t2 线、B 代理做 t4 线——各自完成后直接 flow MCP `SET status:'done'` 自己的任务节点(不回传主会话中转)
4. 主会话轮询图(read_cypher)直到 t2/t4 均 done,再串行做 t3/t5,最后 t6
5. **断言(全过 = PASS)**:
   - `MATCH (t:Task) RETURN count(t)` = 6
   - 6 节点全 done
   - NEXT 边 6 条、无 BACK(或记录到的 BACK 均带 why)
   - 并发期间无 write-write conflict 报错(子代理各自只写自己的节点)

## 断言工具

图终态断言直接用 flow/research MCP 的 read_cypher;hook/状态栏断言用管道喂载荷新构建二进制比对。全部断言过 = 评估 PASS,结果记入本目录 `results/<日期>-<评估名>.md`。
