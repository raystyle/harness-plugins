---
name: graph
description: "Project graph notebook over relate — the .graph/ folder at project root is a markdown graph store (node = note with frontmatter properties, relationship = [[wikilink]], body property, CLI 面单可改名); query/write it with Cypher via the graph MCP tools or the relate CLI. Use when the user says 图谱、项目图、.graph、查图、记关系、graph the project、build a knowledge graph of this codebase, or wants to model entities (files, decisions, people, services) and their relations as queryable markdown notes. Do not use for general note-taking (no graph semantics) or remote Neo4j work (relate pull/push, separate concern)."
---

# graph — 项目图数据笔记(.graph/ markdown 图存储)

项目根 `.graph/` = 一个 relate markdown 图库:**节点是笔记,frontmatter 是属性,`[[wikilink]]` 是关系,正文是 `body` 属性(serve 面默认;CLI 面单可 `--markdown-body-properties text` 改名)**。Obsidian 直接打开可编辑,git 可 diff,Cypher 可查询。

## 两张面

| 面 | 形 | 用途 |
|---|---|---|
| MCP 工具(server 名 graph;工具全名 mcp__plugin_harness-graph_mdgraph__*) | `mcp__plugin_harness-graph_mdgraph__read_cypher` / `write_cypher` / `get_schema` 等 | 会话内查询/写入(插件注册,stdio 挂 `.graph/`) |
| CLI | `relate -d .graph --snapshot-format markdown --markdown-body-properties text "<Cypher>"` | 脚本/终端直用 |

两面对同一个库;CLI 是 MCP 不在时的兜底。

## 读写形

```bash
# 查询(加 --json 出机器可读形)
relate -d .graph --snapshot-format markdown --markdown-body-properties text \
  "MATCH (f:File)-[:DEPENDS_ON]->(g:File) RETURN f.path, collect(g.path) AS deps"

# 建模:实体节点 + 关系
relate -d .graph --snapshot-format markdown --markdown-body-properties text \
  "CREATE (:Service {name: 'gateway', text: '入口网关'})-[:CALLS]->(:Service {name: 'auth', text: '认证服务'})"
```

**磁盘形**(人可直接编辑,重启查询自动生效):

```markdown
---
type: Service
name: gateway
CALLS:
  - "[[Service/auth]]"
---
入口网关
```

- 节点文件:`.graph/<label>/<name>.md`(多关系在 frontmatter 各起一节,值是 wikilink 数组)
- 编辑纪律:改 frontmatter/wikilink 即改图;`log.md` 是 WAL、`index.md` 是根索引,**不手编辑**

## 建模套路

- **代码图谱**:节点 `:File {path}` / `:Service {name}`,边 `:DEPENDS_ON` / `:CALLS`——先例:模块依赖、服务拓扑
- **决策图谱**:节点 `:Decision {id, status}`,边 `:SUPERSEDES` / `:RELIED_ON`
- **团队/资源**:节点 `:Person` / `:Machine`,边 `:OWNS` / `:RUNS_ON`
- 属性名用蛇形(`created_at`);`type` 键是节点 label 的落盘位

## 边界与坑

- **单进程**:relate 是单进程引擎——同库同时只能一个进程持有;MCP 会话与 CLI 错开用,写入期不要并行开第二个(报 write-write conflict)。要跨进程并发走 `serve --bolt/--http`(本插件不默认开)
- **`--read-only`**:只查不写时 MCP 可配 `--read-only` 防误写
- **markdown 模式无并发编辑保护**:外部编辑器与查询进程错峰;编辑后首次查询自动重载
- `.graph/` 进不进 git 由项目定(决策图谱建议进,运行态图谱建议 ignore)
- 语法/方言细节与全部 CLI 旗标:`relate agent-context` 一屏简报;深度文档 [relatedb.ai](https://relatedb.ai/docs/reference/cli/flags/)
