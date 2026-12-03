# tlm references

## 查询工具优先级(实测,2026-12-03)

当前 openobserve MCP server 版 SearchSQL 对 **traces 流**报 "stream not found"
(type 参数透传缺失;logs 流正常)。工具选择:

| 查什么 | 首选 | 备注 |
|---|---|---|
| 最近 span 列表 | `GetLatestTraces`(filter `service_name='...'`) | 窗口 µs |
| 字段/类型 | `StreamSchema`(type: traces) | schema-first 第一步 |
| SQL 聚合(logs) | `SearchSQL` | traces 有 bug 时降级 |

## ingest 校验(curl 直查)

OTLP 发送返回 200 ≠ 可查(retention 拒过期时间戳)。查证:

```bash
curl -s "$OPENOBSERVE_URL/api/$OPENOBSERVE_ORG/_search?type=traces"   -H "Authorization: $OPENOBSERVE_AUTH_TOKEN" -H "Content-Type: application/json"   -d '{"query":{"sql":"SELECT service_name, operation_name, duration FROM \\"default\\" LIMIT 5","start_time":<µs 1h 前>,"end_time":<µs now>,"from":0,"size":5}}'
```

窗口单位**微秒**;命中 `service_name=harness-call-*` 即端到端通。
降级道必须写明正道与原因(「自己的工具自己走」判例)。
