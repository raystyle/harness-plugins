---
name: flow
description: "Development task flow over the .flow/ graph — plan tasks as a directed graph (NEXT edges = planned order), execute them with the Task tools (TaskCreate/TaskUpdate), and record mid-execution discoveries as BACK edges (cycles) back to completed nodes; the flow MCP (mcp__plugin_harness-graph_flow__*) stores the task graph — flow and state; the Task tools only record progress (Goal line). Use when the user says 按流程开发、任务流程、开发清单、跑一遍任务图, or before starting a multi-step development task with dependencies. Do not use for research precedents (research skill) or general Cypher on the research library (graph skill)."
---

# flow — 开发任务流程(.flow/ 任务图 × Task 工具)

一句话:**单次开发任务 = 一张有向有环图,图即流程和状态**——`NEXT` 边是流程(计划序,树/DAG),`BACK` 边是执行后回连(环,带 why),节点 status 是状态;`.flow/` markdown 库是流程与状态的唯一真相;Task 工具(TaskCreate/TaskUpdate)只记录进度——Goal 行/任务面板给人看。

## 数据模型

`.flow/` 是独立 relate markdown 库(flow MCP 挂载),单 label 单次任务生命周期:

- 节点 `(:Task {name, title, status: planned|active|done|dropped, text})`——name=kebab-case=文件名
- 边 `[:NEXT]`(Task→Task):计划序,建图时定(树/DAG)
- 边 `[:BACK {why}]`(Task→Task):执行后回连(环语义)——完成 T3 时发现它源于 T1 的计划缺口,回连记录 why

## 工作流四步

### 1. 建图(首跑先 mkdir;复杂需求先 plan;陌生域先例先行)

```bash
mkdir -p .flow   # 首次使用;库随任务完结可整目录清掉
```

- **简单流程**(任务清楚):直接拆任务建图
- **默认入口(代码库相关任务)**:先派 **investigator 子代理**(本插件 agents/,ds-cc-flash,只读)做建图前调查——返回任务拆分建议(name/验收/NEXT 序/风险),主会话据此建图;纯文案/单文件小改可跳过直建
- **复杂需求**:先进 plan mode(EnterPlanMode)——plan 的探索阶段同样默认走 investigator;用户批准后计划步骤即 Task 节点,计划文件里的任务清单与图一对一
- **陌生域(先例研究先行)**:涉及没做过的技术/不确定的设计决策时,先用 **research skill** 调研先例(gh 搜→沉淀 `.research/`),产出裁定后回来建图——研究的 `裁决` 章直接喂 Task 拆分;两库衔接:research 库记「为什么这么设计」,flow 库记「怎么执行」。例:要引入某个新库 → 先 research 调研(选型裁定)→ flow 建图实施
- **规格先行**(用户给了 spec 或需要 spec):先建 `(:Task {kind:'spec'})` 节点收规格(验收标准进 text),后续任务 NEXT 挂它;实现任务以 spec 为唯一真相,完成即对照验收

一次性建图(参考 ralph 判例:N 个任务并行 tool_use 块种子化,单次模型往返):

```text
write_cypher statement="CREATE (:Task {name: 'impl-core', title: '核心实现', status: 'planned', text: '一句话'}),
(:Task {name: 'add-tests', title: '补测试', status: 'planned', text: '一句话'}),
(:Task {name: 'docs-update', title: '文档更新', status: 'planned', text: '一句话'})"
write_cypher statement="MATCH (a:Task {name:'impl-core'}), (b:Task {name:'add-tests'}) CREATE (a)-[:NEXT]->(b)"
```

同时 TaskCreate 对应 CC 任务(并行块)记录进度——`addBlockedBy` 对齐图依赖,Goal 行实时显示 done/total。**图是结构与执行真相,Task 工具只记录进度**。

### 2. 按图执行

取「无未完依赖的下一个」:

```text
read_cypher statement="MATCH (t:Task {status:'planned'}) WHERE NOT EXISTS { MATCH (p:Task)-[:NEXT]->(t) WHERE p.status <> 'done' } RETURN t.name, t.title"
```

每个任务:TaskUpdate `in_progress` → 图同步 `SET status:'active'` → 干活 → 完成时**双写**:`TaskUpdate completed` + `SET status:'done'`。

**执行方式按任务规模选**(图与 TaskCreate 永远留主会话——子代理无 Task 工具):

- **主会话直做**:小改动/需要上下文的活(改动文件 ≤3、依赖会话积累的理解)
- **子代理(Agent 工具)委派**:独立可隔离的活(格式转换/批量修改/独立模块实现/只读调查)——传完整上下文(文件路径+行号+验收标准),子代理返回结果即对照验收
- **并发编排(图是共享黑板)**:图上无依赖关系的多个 planned 任务 → **单条消息内多个 Agent 并行块同时派出**——子代理可调 flow MCP(与主会话共享图),各自把自己完成的任务 `SET status:'done'`,主会话按图汇总;图即并发协作的共享真相,无需传递中间状态。TaskCreate/双写的「进度记录」部分留主会话,「图状态写回」子代理直写

**TDD 任务**(`kind:'tdd'` 或涉及测试的任务):执行序内循环 = 先写失败测试(red)→ 最小实现转绿(green)→ 重构(refactor);每个循环点是一个 Task 节点或节点内步骤,不跳过 red 直接写实现:

```text
write_cypher statement="CREATE (:Task {name: 'tdd-auth', title: 'auth 模块 TDD', kind: 'tdd', status: 'planned', text: '红绿重构循环:失败测试→实现→重构,每循环一次提交'})"
```

### 3. 回连(环语义)

执行中发现计划外工作:

```text
write_cypher statement="MATCH (n:Task {name:'docs-update'}), (o:Task {name:'impl-core'}) CREATE (n)-[:BACK {why: '实现时发现核心改动漏了接口文档'}]->(o)"
```

需要执行的就 TaskCreate 追加 CC 任务 + 图建新节点;只记录因果的只建边。

### 4. 收流程

全部 done → 复盘(回连清单 = 计划偏差记录):

```text
read_cypher statement="MATCH (n:Task)-[b:BACK]->(o:Task) RETURN n.name, o.name, b.why"
```

`.flow/` 是单次开发工件:可整目录删除(下次首开重新 bootstrap),或留档给同域任务参考。

## 库操作(flow MCP:Cypher 日常面)

`.flow/` = relate markdown 图库:Task 节点是笔记(每任务一文件)、`[[wikilink]]` 是关系、text 落正文。工具全名 `mcp__plugin_harness-graph_flow__*`(read_cypher / write_cypher / get_schema)。

### 读写形

```text
# 查全图状态
read_cypher statement="MATCH (t:Task) RETURN t.name, t.status ORDER BY t.name"
# 取可执行任务(无未完前置)
read_cypher statement="MATCH (t:Task {status:'planned'}) WHERE NOT EXISTS { MATCH (p:Task)-[:NEXT]->(t) WHERE p.status <> 'done' } RETURN t.name, t.title"
# 回连链(一个任务的返工因果)
read_cypher statement="MATCH p=(t:Task {name:'docs-update'})-[:BACK*..3]->(o) RETURN [n IN nodes(p) | n.name] AS chain"
# 批量建图(单次往返)
write_cypher statement="CREATE (:Task {name:'a', title:'A', status:'planned', text:'x'}), (:Task {name:'b', title:'B', status:'planned', text:'y'})"
```

### 归档规约

- 磁盘形 `.flow/Task/<name>.md`:frontmatter 是属性(type/name/status + NEXT/BACK wikilink),人可直接编辑,库重开自动生效;违规文件不入图
- `name` = kebab-case = 文件名(markdown 模式 key);同 name 同节点(更新而非新建)
- `log.md`/`index.md`/`.relate/` 是引擎区,手编辑 = 图损坏

### 边界与坑

- **单进程**:同库同时只能一个进程持有(harness-flow MCP 与 relate CLI 错开用;重叠写报 write-write conflict)
- **写入先进 WAL**(durable),`.md` 在 checkpoint 落盘(60s;进程退出必 checkpoint)
- **建节点必须带 `name`**(缺 name 引擎乱选 key 当文件名)
- 与研究库(`.research/`,harness-research MCP)是两个独立库,零共享,操作别混

### MCP 连接故障处理(CONNECTION_CLOSED 修复流程)

症状与根因链、修复序与 research skill「库操作」节同(孤儿 serve 持库/锁文件残留/失败缓存,完整流程见 research skill);本库同样适用:杀 serve → 删 `.flow` 锁文件 → 清缓存 → 重启。预防:serve 持库时禁 `rm -rf .flow`(checkpoint 写回 + 引擎态错乱;清库走 `MATCH (n) DETACH DELETE n`)。

## 纪律

- **图操作只走 harness-flow MCP**(mcp__plugin_harness-graph_flow__write_cypher / read_cypher);研究库操作在 research MCP(同插件),两者不混
- **双写纪律**:状态变更必须 Task 工具与图同步;冲突时以图为准(Task 工具无 BACK/why 面)
- **Task 工具边界**:子代理没有 Task 工具(嵌套限制)——委派子代理干活时,清单在主会话管理
- **回连必须带 why**:无 why 的 BACK 边 = 没有信息量的环
- **name=kebab-case**(markdown 模式 key=文件名)
- 每任务一文件(`.flow/Task/<name>.md`),checkpoint 60s 落盘,Obsidian 可开
