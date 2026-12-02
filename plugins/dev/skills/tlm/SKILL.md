---
name: tlm
description: Production telemetry for improving a running project — instrument it with the OTel SDK, ship logs/metrics/traces to OpenObserve, then query real traffic to find slow paths, error hotspots, and regressions and turn them into fixes. Use when the user says 生产环境、线上问题、慢查询、错误率、性能回退、埋点、接入遥测、接入 OpenObserve、遥测分析、instrument production, analyze real traffic, or when a project has (or is about to have) real users and needs data-driven improvement. Do not use for dev-time benchmarking without production traffic (local baseline runs belong to the project's own verify/test step) or for rule formation (evo skill).
---

# tlm — 生产环境遥测接入与分析(telemetry)

用**真实流量数据**驱动项目改进:项目跑在生产(或类生产的真实负载)后,接入遥测 → 查询线上行为 → 定位慢路径、错误热点、性能回退 → 产出修复清单。定位是生产环境分析改进,不是开发期基准测试(本地基线归项目自己的验证步骤)。

闭环三步,数据说话:

```text
接入(埋点,一次性)→ 分析(线上真实流量查询)→ 改进(修复清单进开发流程)
```

## ① 接入(项目埋点,一次性)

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

埋什么——**只埋生产改进会用到的问题面**,从"上线后想知道什么"倒推:

- 用户可感的慢:请求/命令耗时分布(p50/p95/p99)、关键路径 span 链
- 出错的真相:错误分类计数、失败重试、退出码分布
- 容量与回退:QPS/资源占用时序(发版前后对比的底)

埋点成本超过价值时不埋——遥测服务于改进,不是义务。

## ② 分析(线上真实流量查询)

查询工具来自本插件(dev)自持的 openobserve 远程 MCP。**schema-first**:先 `StreamList` 定位流,`StreamSchema` 看字段(大小写敏感,UDS 优先),再写 SQL。

**工具优先级**(实测:当前 server 版 SearchSQL 对 traces 流报 "stream not found",type 参数透传缺失;GetLatestTraces/StreamSchema 正常):

| 查什么 | 首选 | 备注 |
|---|---|---|
| 最近 span 列表 | `GetLatestTraces`(filter `service_name='...'`) | 窗口 µs |
| 字段/类型 | `StreamSchema`(type: traces) | schema-first 第一步 |
| SQL 聚合(logs 流) | `SearchSQL` | logs 正常;traces 有上述 bug,降级用 GetLatestTraces + 直查 |

降级道(curl REST 直查)与判据见「验证已发上去」节——降级要写明正道与原因。

验证式写作:写完先小窗口小 `size` 跑一遍(`start_time`/`end_time` 微秒时间戳,不在 SQL 里写时间谓词),报错读信息修,同错两现或三试不过就停下带错误给用户。

生产改进的常见分析形:

| 问题 | 查询面 | 产出 |
|---|---|---|
| 慢路径 | traces 按 duration 直方图,圈 p99 高的 operation | 优化目标清单(带真实耗时,非猜测) |
| 错误热点 | logs 按错误分类时序聚合,对比发版前后 | 高频错误的根因排查入口 |
| 性能回退 | 基准操作 span 耗时随发版时间的分布 | 回退引入的版本定位 |
| 用户行为 | 关键事件计数与漏斗 | 功能使用面证据(砍/留决策) |

## ③ 改进(分析结果进开发流程)

分析产出不是报告终点,是修复起点:

- 每个定位到的问题带**数据指纹**(p99 数值、错误率、影响的 operation)落修复清单——memory 或 issue
- 修复进 evo 循环(evo ① 需求入口收遥测告警与数据分析结论);修完靠同一查询验证指标回落——**用上线后的同形查询对比修复前曲线**,不是只跑一次本地测试就宣称修好
- 告警(openobserve alert)可自动化入口:错误率/延迟阈值触发即成新需求

## 验证已发上去(ingest 校验)

OTLP 发送返回 200 不等于可查(retention 会拒过期时间戳)。查证形:

```bash
curl -s "$OPENOBSERVE_URL/api/$OPENOBSERVE_ORG/_search?type=traces"   -H "Authorization: $OPENOBSERVE_AUTH_TOKEN" -H "Content-Type: application/json"   -d '{"query":{"sql":"SELECT service_name, operation_name, duration FROM \"default\" LIMIT 5","start_time":<µs 1h 前>,"end_time":<µs now>,"from":0,"size":5}}'
```

窗口单位**微秒**(MCP 的 GetLatestTraces 也用 µs);命中 `service_name=harness-call-*` 即端到端通。

## 边界

- 开发期基准测试(无生产流量)归项目验证步骤,不在此;规则养成走 evo skill
- evo 循环流程见 evo skill;本 skill 产出可作其 ① 需求入口
- 连接配置:`OPENOBSERVE_URL` / `OPENOBSERVE_ORG` / `OPENOBSERVE_AUTH_TOKEN`(`Basic <base64>`)放 `~/.claude/settings.json` 的 `env`;未配置时服务返回 unauthorized,插件面不炸
