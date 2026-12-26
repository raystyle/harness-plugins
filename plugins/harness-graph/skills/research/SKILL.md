---
name: research
description: "Research library over the .research/ markdown graph store — two faces in one: ① research pipeline (gh-search precedent repos, code, commits, issues → settle into the graph, requirement as root), ② everyday Cypher operations on the library (query/write/modeling, four graph shapes, archive conventions) via the harness-research MCP tools. Use when the user says 调研这个需求、找先例、研究一下怎么做 X、查业界实现、沉淀调研结果、research the requirement、查图、记关系、graph the project, or before starting a non-trivial feature. Do not use for dev task flows (flow skill) or herdr mesh operations (bus skill)."
---

# research — 需求调研 → 图文档(gh 先例研究 + .research 沉淀)

调研工作流:gh 搜索业界先例(仓库/代码/提交/bug)→ 深度分析 → 沉淀为 `.research/` 查询图。**需求节点是图的根**——所有发现挂它下面,事后 `MATCH (r:Requirement)-[*1..2]->(n) WHERE r.id='X' RETURN n` 一次取回全部调研资产。

## 执行编排(默认走子代理)

**默认**:步骤 2-3(gh 搜先例 + 沉淀节点)由 **researcher 子代理**执行(本插件 agents/,ds-cc-flash)。分工:主会话做步骤 0-1(需求转译 + 建 Requirement 根节点)与步骤 4-5(收根裁定,需要全貌判断)——中间的搜索与沉淀整体派给 researcher,完成后主会话验收(read_cypher 查图)再收根。例外:极小调研(单仓单问题)主会话直做。

## 流程五步

### 0. 需求理解与复述:原始诉求 → 专业研究目标

用户的需求原始表述(口语、碎片、隐含上下文)必须先转译为专业研究目标再开工——**这是流程的第一步,跳过它直接 gh 搜 = 对错误问题做正确研究**。转译动作:

1. **复述**:用一段话重述需求(用户视角的 what & why),向用户确认理解无误
2. **转译为研究目标**:拆出三要素——研究问题(要回答什么)、范围(查什么域、排除什么)、产出形(裁决/清单/数据源对照/坑位表)
3. **可判定完成**:目标写成可判定的形(「回答 X 数据源在哪」可判定;「了解 X」不可判定)

例:用户说「状态栏显示 goal 和 loop 即 cron」→ 研究目标「实锤 CC 会话任务(goal)与定时任务(cron/loop)的数据落盘位置与读取方式,产出三数据源对照与实现优先级裁定,支撑 statusline 渲染」。

### 1. 建根:需求节点先行(带研究目标)

```text
write_cypher statement="CREATE (:Requirement {name: 'iii-worker-scripts', title: '脚本 worker 编排能力调研', status: 'researching', created: '2026-12-26', text: '一句话需求', `背景`: '用户原始诉求 + 动机', `方法`: '研究路线', `构成`: '子图清单(结题时回填)', `裁决`: '结论(结题时回填)'})"
```

**建根必带研究目标**:`背景` 章写清用户原始诉求与动机;`方法` 章写研究路线(转译自流程第 0 步);`构成`/`裁决` 结题时回填。

### 2. gh 搜先例(gh search 三层)

```
repos:  gh search repos "skill evaluation" --limit 10 --json fullName,description,stargazersCount
code:   gh search code "ToolUseBlock Skill" --language rust --limit 20
commits/issues: gh api "search/issues?q=repo:anthropics/claude-code+skill+trigger" (bug 史=坑位富矿)
```

门槛:星数量级匹配(通用 ≥1k/领域 ≥100/官方出品)、近半年有 push、issue 处理可见;同类对照 2-3 个选头部。

### 3. 沉淀节点:仓库/文件/坑

```text
# 先例仓库节点(挂在需求下)
write_cypher statement="MATCH (r:Requirement {id: 'iii-worker-scripts'}) CREATE (r)-[:FOUND_IN {why: '官方脚本 worker 形'}]->(:Repo {name: 'relatedb/relate', stars: 0, role: 'reference', text: '单进程嵌入式图库;MCP 由 serve --mcp 提供'})"

# 关键文件节点(仓库下)
write_cypher statement="MATCH (repo:Repo {name: 'relatedb/relate'}) CREATE (repo)-[:EXPOSES]->(:File {path: 'docs/limitations.md', text: '单进程约束/256 快照 pin/并发写冲突——架构红线'})"

# 坑节点(bug/issue 沉淀,挂在发现它的仓库或文件下)
write_cypher statement="MATCH (repo:Repo {name: 'anthropics/claude-code'}) CREATE (repo)-[:PITFALL]->(:Pitfall {name: 'spawn-enoent', text: 'node spawn 裸名走进程 env PATH,不继承后注册的用户 PATH 位', fix: 'MCP command 用绝对路径'})"
```

### 4. 结构语义(四种图形状)

**主结构 = 有根有序树**:需求为根、发现分层悬挂、遍历即汇报序——这是研究文档的骨架,因为它回答"这个需求我们查到了什么、结论是什么"这个天然有序的问题。三种树形对照(为什么选有序):

| 树形 | 拿它当研究文档的问题 |
|---|---|
| **有根有序树**(选它) | 调研有汇报序:先例对照在前、坑位居中、选型裁定收尾——子节点顺序就是阅读序 |
| 有根无序树 | 只适合等价归类(同类坑归桶),丢掉"先看什么后看什么" |
| 无序森林 | 每需求一棵 = 本仓 `.research` 的整体形态(多需求并存),但单棵内部必须有序 |

骨架之上,两类边会长出别的形状(语义驱动,不是设计目标是自然长成):

| 结构 | 用在哪 | 本 skill 的实例 |
|---|---|---|
| **有根有序树** | 分层汇报/决策链 | 需求→发现→证据主链(根=Requirement,边向叶) |
| **有向无环图(DAG)** | 依赖/推导复用 | File→File 的 DEPENDS_ON(依赖无环);证据多源引用(多父共享子) |
| **有向有环图(允许环)** | 迭代/互指 | COMPARES 对照对(互相参照);PITFALL 与 Fix 互指(坑↔解) |
| **有根无序树** | 等价归类 | 同类 Pitfall 归桶(根=Pitfall 类目,子无先后) |

**纪律**:边语义定形状——FOUND_IN/EXPOSES/ADOPTS/REJECTED 保持树形(根单链向下,不回指);DEPENDS_ON/COMPARES 允许 DAG/环;查询时 `WHERE id(r) <> id(n)` 防自环,报环走 `path` 判断。**调研图按形状查**:取汇报序=树遍历,查依赖闭包=DAG 可达,查坑-解对=环上双边。

#### 关系词汇表(统一次查询可用)

| 边 | 语义 |
|---|---|
| FOUND_IN | Requirement → Repo(需求在哪个仓找到先例) |
| EXPOSES | Repo → File(仓库的关键文件/文档) |
| PITFALL | Repo|File → Pitfall(坑位,fix 属性给解法) |
| COMPARES | Repo → Repo(同类对照,edge 属性=结论) |
| ADOPTS | Requirement → Repo(最终选型裁定,status 变 decided 时记) |
| REJECTED | Requirement → Repo(否决,edge 属性=为什么) |

### 5. 收根:查询取回、状态翻面与归档索引

```text
# 一棵子树取回全部调研资产
read_cypher statement="MATCH (r:Requirement {id:'iii-worker-scripts'})-[e]->(n) RETURN type(e), n.id, n.name, n.text"

# 立项翻面
write_cypher statement="MATCH (r:Requirement {id:'iii-worker-scripts'}) SET r.status='decided'"

# 研究任务索引:全部需求按状态一屏(即「每次研究任务的归档索引」)
read_cypher statement="MATCH (r:Requirement) RETURN r.name, r.title, r.status, r.created ORDER BY r.created"
```

**收根三件**:①`构成`/`裁决` 章回填(结题报告);②`status` 翻面(researching → decided/rejected);③索引查询可随时一屏取回全部研究任务——每需求一棵树、根节点即索引条目,不需要额外索引文件。

## 纪律

- **产物落位严格**(研究文档独立库 .research/,research MCP 即挂此(与 flow MCP 同属 harness-graph 插件)):每个需求一棵调研子图,产物全部落 label 目录——`.research/Requirement/<需求名>.md`(根)、`.research/Repo/<owner/repo>.md`(先例仓)、`.research/Pitfall/<坑名>.md`(坑位)、`.research/File/<路径形>.md`(关键文件);label 目录已定,不按 skill 加层

- **命名规范(业界先例对照裁定,MADR/Rust RFC/Obsidian vault 三流调研)**:
  - **文件名 = name 属性 = kebab-case**(MADR decision 0005 use-dashes-in-filenames 的同款裁定;禁空格/下划线/中文文件名)
  - **不加 NNNN 编号前缀**:RFC 流的编号为可引用(ADR-0005),我们 name 即标识符(MADR 0006 use-names-as-identifier 同款裁定)——图查询走 name,编号是冗余
  - **Repo 名保留 owner/repo 斜杠形**(如 anthropics/claude-code.md):与 gh 的 owner/repo 心智模型一致,一眼识别「谁家的什么仓」;否决拍平成 owner-repo(丢层级信息,查询名还得转译)
  - **label 目录首字母大写**(Requirement/Repo/File/Pitfall):与 Cypher 标签一致

- **图操作只走 MCP**(write_cypher/read_cypher);gh search/api 只读;发现可溯(每节点 text 带出处:仓/issue 号/文件路径)
- **先搜后建**:步骤 2 前先查 `.research` 是否已有同 id 需求(`MATCH (r:Requirement {id:'X'}) RETURN r`),重复调研 = 浪费
- **需求先转译后开工**:用户原始表述必须经流程第 0 步复述+转译为专业研究目标(研究问题/范围/产出形,可判定完成),根节点的 `背景`/`方法` 章即转译产物——禁止跳过直接 gh 搜
- **每次研究任务入档即索引**:一个研究任务 = 一个 Requirement 根节点(带 name/title/status/created),任务清单天然可查(`MATCH (r:Requirement) RETURN r.name, r.status, r.created ORDER BY r.created`),结题回填 `构成`/`裁决` 并翻 status
- **每个节点必须带 `name`**(markdown 模式的 key 属性=文件名;缺 name 引擎乱选 key,实测 Pitfall 拿 fix 当文件名)——name 用 kebab-case,与归档文件名一致
- **研究文档必须有明确的结构和章节**(env `RELATE_MARKDOWN_BODY_PROPERTIES` 按 label 配置章节属性,text 恒为首属性落正文,后续属性各渲染 `## <属性>` 节,Obsidian 大纲导航)。每类节点的章节模式(缺章节的属性不建,Cypher 属性名用反引号):
  - **Requirement**:`text`(一句话需求)→ `背景`(动机与上下文)→ `方法`(调研路线)→ `构成`(子图清单)→ `裁决`(结论/选型)
  - **Repo**:`text`(一句话定位,星数/语言)→ `定位`(它是什么、核心面)→ `贡献`(对本需求:具体文件/issue/机制,带出处)→ `裁定`(采纳/否决了它的什么+理由;无则省)
  - **File**:`text`(一句话)→ `机制`(该文件暴露的细节)→ `角色`(在本仓决策中的位置)
  - **Pitfall**:`text`(一句话症状:怎么发现的)→ `根因`(机制层面,不猜)→ `fix`(可执行解法)→ `复发`(复发条件/同型变体;无则省)
  - 通用:正文可 `\n\n` 分段;列表用 `- ` 行;数字/版本/路径/commit hash 精确引用;禁止推测性注记入册;一行内容 = 没沉淀,宁可不建节点
- **Pitfall 的 fix 独立成节**:env 已按 label 配置(见上)——Pitfall 的 text/根因/fix/复发 分节渲染;其他 label 的章节见各自模式;未配置进表的属性留 frontmatter
- **被否决的也入册**(REJECTED + 理由)——下次同域调研先查图,不重走死路
- 边界:cypher 语法细节(见文末「库操作」节);gh 工具速查(CC 内置 gh CLI)

## 库操作(research MCP:Cypher 日常面)

`.research/` = relate markdown 图库:节点是笔记、frontmatter 是属性、`[[wikilink]]` 是关系、正文属性按 label 分章节(env 配置,见归档规约)。工具全名 `mcp__plugin_harness-graph_research__*`(read_cypher / write_cypher / get_schema)。

### 读写形

```text
read_cypher statement="MATCH (f:File)-[:DEPENDS_ON]->(g:File) RETURN f.path, collect(g.path) AS deps"
write_cypher statement="CREATE (:Service {name: 'gateway', text: '入口网关'})-[:CALLS]->(:Service {name: 'auth', text: '认证服务'})"
```

磁盘形 = 严格归档规约(人可直接编辑,库重开自动生效;违规文件不入图):

```markdown
---
type: Service
name: gateway
CALLS:
  - "[[Service/auth]]"
---
入口网关
```

### 归档规约

- `<label>/<name>` 双段即节点唯一地址;name 用 kebab-case(中文保留,禁 `/` `\` 空格);同 label 同 name = 同节点(更新而非新建)
- 改 frontmatter/wikilink 即改图;关系边写在边起点节点的 frontmatter;`log.md`/`index.md`/`.relate/` 是引擎区,手编辑 = 图损坏
- 多库结构:每类图独立隐藏目录各起各的 MCP——研究库 `.research/`(harness-research MCP),任务流程库 `.flow/`(harness-flow MCP),零共享

### 建模四结构(先选形状再落边)

| 结构 | 语义 | 词汇实例 | 查询法 |
|---|---|---|---|
| **有根有序树** | 分层汇报/决策链 | 调研图(需求为根) | `MATCH path=(r)-[*1..3]->(n)` 按深度取序 |
| **有向无环图(DAG)** | 依赖/派生 | `:File`-[:DEPENDS_ON]->(无环是契约) | 可达闭包 `MATCH (a)-[:DEPENDS_ON*]->(b)` |
| **有向有环图** | 迭代/互指 | 服务互调 `:CALLS`(双向对);坑↔解互指 | 限深 `MATCH p=(a)-[:CALLS*1..3]->(a)` |
| **有根无序树** | 等价归类 | 标签桶 | `MATCH (c:Category)-[:HAS]->(n) RETURN c, collect(n)` |

形状由边的语义定,不混用;同一对节点两种边即成环,要 DAG 就单向+分层抽象。

### 边界与坑

- **单进程**:同库同时只能一个进程持有(MCP 会话与 CLI 错开,重叠写报 write-write conflict);跨进程走 serve --bolt/--http
- **建节点必须带 `name`**(markdown 模式 key=文件名;缺 name 引擎乱选 key,实测 Pitfall 拿 fix 当文件名)
- **写入先进 WAL**(durable),`.md` 在 checkpoint 落盘(env RELATE_CHECKPOINT_INTERVAL_SECS=60,视图滞后 ≤60s;进程退出必 checkpoint)
- `.research/` 研究文档建议进 git;`.flow/` 运行态任务图建议 ignore
- CLI 深度文档 [relatedb.ai](https://relatedb.ai/docs/reference/cli/flags/)

### MCP 连接故障处理(CONNECTION_CLOSED 修复流程)

症状:会话启动后 research/flow MCP 报 CONNECTION_CLOSED / "Skipping connection (recent failure cached)"。根因链(实测闭环):CC 退出不清理 MCP 进程(已知 bug anthropics/claude-code#1935)→ 孤儿 serve 持库;强杀进程(Stop-Process -Force)不留清理机会 → `.relate.lock`/`.relate.writer` 锁文件残留 → 新会话 spawn serve 判库被锁拒开 → 失败进 `~/.claude/mcp-needs-auth-cache.json` 15 分钟跳过重试。

修复序(全部做完再重启会话):

```bash
# 1. 杀全部 relate serve(含孤儿)
pwsh -NoProfile -c "Get-Process relate -ErrorAction SilentlyContinue | Stop-Process -Force"
# 2. 删两库残留锁文件(库根 + wal 目录)
rm -f .research/.relate.lock .research/.relate.writer .flow/.relate.lock .flow/.relate.writer
rm -f .research/.relate/wal/.relate.lock .research/.relate/wal/.relate.writer .flow/.relate/wal/.relate.lock .flow/.relate/wal/.relate.writer
# 3. 清 MCP 失败缓存
python -c "import json,os; json.dump({},open(os.path.expanduser('~/.claude/mcp-needs-auth-cache.json'),'w'))"
# 4. 重启会话
```

验证:重启后 MCP 工具可经 ToolSearch 加载;或 headless 快测 `claude -p "list research mcp tools"`(绕开交互会话缓存)。预防:退出会话前留意后台 relate 进程;不要在 serve 持库时 `rm -rf` 库目录(checkpoint 会写回旧数据 + 引擎态错乱,正确清库走 MCP `MATCH (n) DETACH DELETE n` 或先杀 serve 再删)。
