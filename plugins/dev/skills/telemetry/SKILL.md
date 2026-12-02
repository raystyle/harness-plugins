---
name: telemetry
description: Instrument, query, and analyze project telemetry with OpenObserve. Guides a project through embedding the OTel SDK (logs, metrics, traces), connecting to the OpenObserve service, and running schema-first SQL/PromQL analysis of slow queries, error rates, and performance baselines. Use when the user says 埋点、接入遥测、接入 OpenObserve、查慢查询、查错误率、性能基线、遥测分析、instrument, add telemetry, query OpenObserve, or when a project needs observability for its CLI/server/agent. Do not use for the evo loop itself (its entry signals may come from telemetry alerts, but the loop is the evo skill).
---

# telemetry — 项目遥测接入与分析(OpenObserve)

给任意项目接上可观测性:埋点(OTel SDK)→ 推送(OTLP)→ 查询分析(openobserve)。对齐 [openobserve/claude-code-plugin](https://github.com/openobserve/claude-code-plugin) 的范式(schema-first 查询、验证式写作),面向私有部署的 OpenObserve 实例(ohmymcp compose)。

## 接入(项目埋点)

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

`stream-name` 头按项目分流(每项目一个 logs/traces stream,查询互不干扰);ingest 凭据模板见 ohmymcp 仓 `services/openobserve/clients/otlp.env`。

埋什么(从问题倒推,不为埋而埋):

- **CLI/服务**:命令耗时分布(慢查询)、退出码/错误分类(错误率)、关键路径 span
- **hook/渲染**:runlog(如 harness-call 的 `~/.config/harness-plugins/state/` jsonl)可离线分析,也可转发 OTLP
- 埋点引入的成本超过价值时,降级为性能基线日志(⑧ 验收时实跑对比),不上 OTel

## 查询(openobserve MCP)

查询工具来自 context 插件的 openobserve MCP(`SearchSQL` / `GetLatestTraces` / `StreamList` / `StreamSchema`)。**schema-first**:先 `StreamList` 定位流,`StreamSchema` 看字段(大小写敏感,UDS 字段优先于自动探测),再写 SQL——不猜字段名是查询成功率的第一保障。

```sql
SELECT histogram(service_name, operation_name, duration) AS p99
FROM traces WHERE duration > 500000 GROUP BY 1, 2
```

验证式写作:写完先小窗口小 `size` 跑一遍(`start_time`/`end_time` 微秒时间戳,不在 SQL 里写时间谓词),报错读信息修,同错两现或三试不过就停下带错误给用户。

## 分析(常见问题定位)

| 问题 | 查询面 |
|---|---|
| 慢查询 | traces 按 duration 直方图,圈 p99 高的 operation |
| 错误率 | logs 按 error 分类的时序聚合,对比发版前后 |
| 性能基线 | 基准任务 span 耗时随时间的分布(evo ⑧ 对比的落点) |

## 边界

- evo 循环自身流程见 evo skill;telemetry 告警可作 evo ① 需求入口
- 连接配置(环境变量)见 context 插件 README(`plugins/context/README.md` 的"环境变量"节)
