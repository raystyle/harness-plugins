---
name: graph
description: "Project graph notebook over relate — the .research/ folder at project root is a markdown graph store (node = note with frontmatter properties, relationship = [[wikilink]], body property, CLI 面单可改名); query/write it with Cypher via the research MCP tools or the relate CLI. Use when the user says 图谱、项目图、查图、记关系、graph the project、build a knowledge graph of this codebase, or wants to model entities (files, decisions, people, services) and their relations as queryable markdown notes. Do not use for general note-taking (no graph semantics) or remote Neo4j work (relate pull/push, separate concern)."
---

# graph — 研究图数据笔记(.research/ markdown 图存储)

`.research/` = 一个 relate markdown 图库:**节点是笔记,frontmatter 是属性,`[[wikilink]]` 是关系,正文属性=MCP 注册 env `RELATE_MARKDOWN_BODY_PROPERTIES`(全局 text 落正文;语法=有序属性表,首属性落 prose,后续各成 `## <属性>` 节,Obsidian 大纲可导航,`Label=p1,p2` 按标签覆写)**。Obsidian 直接打开可编辑,git 可 diff,Cypher 可查询。

## 两张面

| 面 | 形 | 用途 |
|---|---|---|
| MCP 工具(research;全名 mcp__plugin_harness-research_research__*) | `read_cypher` / `write_cypher` / `get_schema` | 查询/写入(插件注册,stdio 挂 `.research/`) |

## 读写形(MCP)

```text
# 查询
read_cypher statement="MATCH (f:File)-[:DEPENDS_ON]->(g:File) RETURN f.path, collect(g.path) AS deps"

# 建模:实体节点 + 关系
write_cypher statement="CREATE (:Service {name: 'gateway', text: '入口网关'})-[:CALLS]->(:Service {name: 'auth', text: '认证服务'})"
```

**磁盘形 = 严格归档规约**(人可直接编辑,重启查询自动生效;违规文件不入图):

```markdown
---
type: Service
name: gateway
CALLS:
  - "[[Service/auth]]"
---
入口网关
```

归档形 = **多库结构**(每类图一个独立隐藏目录,各是独立 relate store,互不干扰):

```text
.research/             # 研究文档库(research MCP 挂这里,harness-research 插件)
├── <label>/           # 一级=节点 label(Requirement/Repo/File/Pitfall/...)
│   └── <name>.md      # 二级=节点 name(kebab-case;中文保留,禁空格/斜杠)
├── .relate/           # 本库引擎区:WAL/manifest/锁——绝不手编辑
├── index.md           # 引擎生成——不手编辑
└── log.md             # 引擎生成——不手编辑
.flow/                 # 开发任务流程库(flow MCP 挂,harness-flow 插件;单次任务用完可清)
```

- **一库一用途一插件**:label 词汇表、checkpoint、ignore 策略都按库独立;研究库=.research/(harness-research),任务流程库=.flow/(harness-flow)
- **新增图库**:建独立隐藏目录 + 插件注册各起各的 MCP——库与库之间零共享

- **命名规约**:`<label>/<name>` 双段即节点唯一地址;name 用 kebab-case(中文保留中文名,禁 `/` `\` 空格);同 label 同 name = 同节点(更新而非新建)
- **编辑纪律**:改 frontmatter/wikilink 即改图;关系边写在"边起点"节点的 frontmatter(`CALLS` 是 Service/gateway 的出边);`log.md`/`index.md`/`.relate/` 是引擎区,手编辑 = 图损坏
- **入图校验**:文件没落进 `<label>/<name>.md` 规约位 = 不被引擎识别,查询不可见——归档错位等于丢失

## 建模四结构(先选形状再落边)

| 结构 | 语义 | 词汇实例 | 查询法 |
|---|---|---|---|
| **有根有序树** | 分层汇报/决策链 | 决策谱系 `:Decision`-[:SUPERSEDES]->;调研图(需求为根) | 根下 `MATCH path=(r)-[*1..3]->(n)` 按深度取序 |
| **有向无环图(DAG)** | 依赖/派生物 | 模块 `:File`-[:DEPENDS_ON]->(无环是契约);evo 边表同构 | 可达闭包 `MATCH (a)-[:DEPENDS_ON*]->(b)`;防环靠建模纪律 |
| **有向有环图** | 迭代/互指/对偶 | 服务互调 `:Service`-[:CALLS]->(双向对);坑↔解互指 | 带路径防死循环:`MATCH p=(a)-[:CALLS*1..3]->(a)` 限深 |
| **有根无序树** | 等价归类 | 标签桶 `:Category`-[:HAS]->(子无序);文件类型分类 | 只查集合 `MATCH (c:Category)-[:HAS]->(n) RETURN c, collect(n)` |

- **代码图谱**:节点 `:File {path}` / `:Service {name}`,边 `:DEPENDS_ON`(DAG)/ `:CALLS`(可环)——形状由边的语义定,不混用
- **决策图谱**:`:Decision {id, status}`,边 `:SUPERSEDES`(有序链,新胜旧)
- **团队/资源**:`:Person` / `:Machine`,边 `:OWNS`(归属树)/ `:RUNS_ON`(映射,可环)
- 属性名用蛇形(`created_at`);`type` 键是节点 label 的落盘位
- **环与树的选择即设计**:同一对节点两种边(如 CALLS 双向)画出来就是环;要 DAG 就单向+分层抽象层

## 姐妹 skill 分工

- **research**:需求调研工作流(gh 搜先例→沉淀为图,需求为根)——建图的前置道
- **graph**(本 skill):图的日常 Cypher 操作/建模套路——建好的图怎么查怎么扩

## 边界与坑

- **单进程**:relate 是单进程引擎——同库同时只能一个进程持有;MCP 会话与 CLI 错开用,写入期不要并行开第二个(报 write-write conflict)。要跨进程并发走 `serve --bolt/--http`(本插件不默认开)
- **`--read-only`**:只查不写时 MCP 可配 `--read-only` 防误写
- **文件名=key 属性**:引擎按 label 推断 key(frontmatter 有 `name`/`title` 且 1:1 对文件名就声明为 key)——**建节点必须带 `name`**(或该 label 约定的 key),否则文件名乱取(实测 Pitfall 取了 fix 属性当文件名)
- **笔记文件不是实时的**:写入先进 WAL(durable,进程被杀不丢数据),`.md` 快照在 checkpoint 落盘(env RELATE_CHECKPOINT_INTERVAL_SECS=60,视图滞后 ≤60s;进程退出必 checkpoint)。外部编辑器改动在库重开时拾起
- `.research/` 进不进 git 由项目定(研究文档建议进,`.flow/` 运行态任务图建议 ignore)
- 语法/方言细节与全部 CLI 旗标:`relate agent-context` 一屏简报;深度文档 [relatedb.ai](https://relatedb.ai/docs/reference/cli/flags/)
