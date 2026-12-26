---
name: flow
description: "Development task flow over the .flow/ graph — plan tasks as a directed graph (NEXT edges = planned order), execute them with the Task tools (TaskCreate/TaskUpdate), and record mid-execution discoveries as BACK edges (cycles) back to completed nodes; the harness-flow MCP (mcp__plugin_harness-flow_harness-flow__*) stores the task graph, the Task tools drive execution (Goal line shows progress). Use when the user says 按流程开发、任务流程、开发清单、跑一遍任务图, or before starting a multi-step development task with dependencies. Do not use for research precedents (research skill) or general Cypher on the research library (graph skill)."
---

# flow — 开发任务流程(.flow/ 任务图 × Task 工具)

一句话:**单次开发任务 = 一张有向有环图**——计划时定 `NEXT` 执行序(树/DAG),执行中发现的新工作回连 `BACK` 边(环)指回已完节点;`.flow/` markdown 库是图真相(含回连与 why),Task 工具(TaskCreate/TaskUpdate)是执行驱动(Goal 行进度/任务面板)。

## 数据模型

`.flow/` 是独立 relate markdown 库(flow MCP 挂载),单 label 单次任务生命周期:

- 节点 `(:Task {name, title, status: planned|active|done|dropped, text})`——name=kebab-case=文件名
- 边 `[:NEXT]`(Task→Task):计划序,建图时定(树/DAG)
- 边 `[:BACK {why}]`(Task→Task):执行后回连(环语义)——完成 T3 时发现它源于 T1 的计划缺口,回连记录 why

## 工作流四步

### 1. 建图(首跑先 mkdir)

```bash
mkdir -p .flow   # 首次使用;库随任务完结可整目录清掉
```

理解需求 → 拆任务 → 一次性建图(参考 ralph 判例:N 个任务并行 tool_use 块种子化,单次模型往返):

```text
write_cypher statement="CREATE (:Task {name: 'impl-core', title: '核心实现', status: 'planned', text: '一句话'}),
(:Task {name: 'add-tests', title: '补测试', status: 'planned', text: '一句话'}),
(:Task {name: 'docs-update', title: '文档更新', status: 'planned', text: '一句话'})"
write_cypher statement="MATCH (a:Task {name:'impl-core'}), (b:Task {name:'add-tests'}) CREATE (a)-[:NEXT]->(b)"
```

同时 TaskCreate 对应 CC 任务(并行块),`addBlockedBy` 对齐依赖——**图是结构真相,Task 工具是执行面板**。

### 2. 按图执行

取「无未完依赖的下一个」:

```text
read_cypher statement="MATCH (t:Task {status:'planned'}) WHERE NOT EXISTS { MATCH (p:Task)-[:NEXT]->(t) WHERE p.status <> 'done' } RETURN t.name, t.title"
```

每个任务:TaskUpdate `in_progress` → 图同步 `SET status:'active'` → 干活 → 完成时**双写**:`TaskUpdate completed` + `SET status:'done'`。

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

## 库操作(harness-flow MCP:Cypher 日常面)

`.flow/` = relate markdown 图库:Task 节点是笔记(每任务一文件)、`[[wikilink]]` 是关系、text 落正文。工具全名 `mcp__plugin_harness-flow_harness-flow__*`(read_cypher / write_cypher / get_schema)。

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

## 纪律

- **图操作只走 harness-flow MCP**(mcp__plugin_harness-flow_harness-flow__write_cypher / read_cypher);研究库操作在 harness-research MCP(harness-research 插件),两者不混
- **双写纪律**:状态变更必须 Task 工具与图同步;冲突时以图为准(Task 工具无 BACK/why 面)
- **Task 工具边界**:子代理没有 Task 工具(嵌套限制)——委派子代理干活时,清单在主会话管理
- **回连必须带 why**:无 why 的 BACK 边 = 没有信息量的环
- **name=kebab-case**(markdown 模式 key=文件名)
- 每任务一文件(`.flow/Task/<name>.md`),checkpoint 60s 落盘,Obsidian 可开
