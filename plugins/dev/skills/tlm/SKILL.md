---
name: tlm
description: OpenObserve integration guide — pick the right OTel SDK per language, configure OTLP export (endpoint/headers/env), ship logs/metrics/traces into OpenObserve, then query real traffic to find slow paths, error hotspots, and regressions and turn them into fixes (bug triage via error-rate aggregation + performance bottleneck analysis via percentile tails); also serves self-reflection telemetry (loop AB / RSI quantification via mcp2cli). Use when the user says 生产环境、线上问题、慢查询、错误率、性能回退、埋点、接入遥测、接入 OpenObserve、遥测分析、遥测怎么接、SDK 配置、instrument production, analyze real traffic, or when a project has (or is about to have) real users and needs data-driven improvement. Do not use for dev-time benchmarking without production traffic (local baseline runs belong to the project's own verify/test step) or for rule drafting (spec skill).
---

# tlm — OpenObserve 开发接入指南(遥测 SDK 开发、配置、接入、分析)

本 skill 是 **OpenObserve 的开发接入指南**:怎么给项目选 OTel SDK、配环境变量、接进 OpenObserve,然后查询真实流量驱动改进。覆盖生产遥测与自省遥测(AB/RSI 量化)两场景;开发期基准测试不在此(归项目验证步骤)。

闭环三步,数据说话:

```text
接入(SDK+配置,一次性)→ 分析(真实流量查询)→ 改进(修复清单进开发流程)
```

## 1. 接入(OpenObserve 开发接入)

各语言用 OTel 标准 SDK(OTLP http/protobuf),零私有依赖:

| 语言 | SDK | 起步 |
|---|---|---|
| Python | `opentelemetry-sdk` + `opentelemetry-exporter-otlp-proto-http` | `OTEL_EXPORTER_OTLP_ENDPOINT` 环境变量即接 |
| Rust | `opentelemetry-otlp` | 同上 |
| Node | `@opentelemetry/exporter-trace-otlp-http` | 同上 |

两条环境变量完成接线:

```bash
OTEL_EXPORTER_OTLP_ENDPOINT=http://<oo-host>/api/<org>
OTEL_EXPORTER_OTLP_HEADERS="Authorization=Basic <b64>,stream-name=<项目名>"
```

`stream-name` 头按项目分流(每项目一个 logs/traces stream,查询互不干扰);ingest 凭据模板见 [ohmymcp](https://github.com/raystyle/ohmymcp) 仓 `services/openobserve/clients/otlp.env`。

埋什么——**只埋生产改进会用到的问题面**,从"上线后想知道什么"倒推:

- 用户可感的慢:请求/命令耗时分布(p50/p95/p99)、关键路径 span 链
- 出错的真相:错误分类计数、失败重试、退出码分布
- 容量与回退:QPS/资源占用时序(发版前后对比的底)

埋点成本超过价值时不埋——遥测服务于改进,不是义务。

本仓三信号分形(接入后在哪查):CC 会话遥测 = logs/metrics 进 `cc_telemetry` org;harness-call 开发 span = traces 进 default org;各服务生产指标 = metrics 进 default org。

## 2. 分析(真实流量查询)

查询工具来自 openobserve-mcp 远程 MCP(注册面在 mcps 插件)。**schema-first**:先 `StreamList` 定位流,`StreamSchema` 看字段(大小写敏感,UDS 优先),再写 SQL。

工具选择与 SearchSQL traces 已知坑见 [references/query-tools.md](references/query-tools.md);程序化分析(CI/脚本,不进 MCP 会话)见 [references/mcp2cli.md](references/mcp2cli.md)。

验证式写作:写完先小窗口小 `size` 跑一遍(`start_time`/`end_time` 微秒时间戳,不在 SQL 里写时间谓词),报错读信息修,同错两现或三试不过就停下带错误给用户。

生产改进的常见分析形:

| 问题 | 查询面 | 产出 |
|---|---|---|
| 慢路径 | traces 按 duration 直方图,圈 p99 高的 operation | 优化目标清单(带真实耗时,非猜测) |
| 错误热点 | logs 按错误分类时序聚合,对比发版前后 | 高频错误的根因排查入口 |
| 性能回退 | 基准操作 span 耗时随发版时间的分布 | 回退引入的版本定位 |
| 用户行为 | 关键事件计数与漏斗 | 功能使用面证据(砍/留决策) |

### bug 与性能瓶颈分析(官方遥测的分析技巧面)

bug 与瓶颈分析不另起炉灶,就是上面四形的组合拳,官方 CC 遥测字段直连:

**bug 面**(错误信号三源交叉):

- `hook_execution` 事件按 `hook_name` + `status`(success/error)聚合——hook 名×错误率定位坏 hook;单独看 error 数无意义,要看**错误率**(错误/总执行,慢流量占比天然大)
- MCP 面错误:`tool_call` 事件带 `server`/`tool`/`duration` 字段,按 server 分组看失败与超时——`status != success` 的事件按 `server` 聚合即 MCP 故障面
- 错误堆栈时序:同一 `error` 签名(错误消息/错误码)按小时桶计数,**突刺 = 新引入 bug 的引入时点**(对照 git log 同时间点的提交定位嫌疑 commit)
- 污点定位:`graph deps <出错文件>` 反查影响面——遥测告诉你"哪里错",graph 告诉你"错在哪条链上"

**性能瓶颈面**(耗时分布,不看均值看尾部):

- p50/p95/p99 分位:histogram(duration) 或 SQL `approx_percentile_cont`;**均值会骗人**(长尾被平均掉),瓶颈在 p99
- 按 operation 聚合的 p99 排序 = 优化目标清单——第一名先打,不是全列都打
- **burn rate 形**((1−SLI)/(1−SLO) 比值,多窗口 1h&5m)判定性能回退是否正在恶化——裸计数比较会误报(流量涨 = 计数涨,不是变慢了)
- 资源关联:慢 operation 的时间窗与 QPS/资源占用时序叠看——**流量峰期才慢 = 容量问题;常态慢 = 代码问题**,修法完全不同

**判例纪律**:分析结论必须带数据指纹(具体 p99 数值/错误率/时间窗),不写"感觉有点慢";修复验证 = 同形查询对比修复前后曲线,不是只跑一次本地测试。

## 3. 改进(分析结果进开发流程)

分析产出不是报告终点,是修复起点:

- 每个定位到的问题带**数据指纹**(p99 数值、错误率、影响的 operation)落修复清单——memory 或 issue
- 修复进 evo 循环(evo 第 1 步需求入口收遥测告警与数据分析结论);修完靠同一查询验证指标回落——**用上线后的同形查询对比修复前曲线**,不是只跑一次本地测试就宣称修好
- 告警(openobserve alert)可自动化入口:错误率/延迟阈值触发即成新需求

ingest 校验(200 ≠ 可查;µs 窗口)见 [references/query-tools.md](references/query-tools.md)。

## 边界

- 开发期基准测试(无生产流量)归项目验证步骤,不在此;规则养成走 evo skill
- evo 循环流程见 evo skill;本 skill 产出可作其第 1 步需求入口
- 连接配置:`OPENOBSERVE_URL` / `OPENOBSERVE_ORG` / `OPENOBSERVE_AUTH_TOKEN`(`Basic <base64>`)放 `~/.claude/settings.json` 的 `env`;未配置时服务返回 unauthorized,插件面不炸
