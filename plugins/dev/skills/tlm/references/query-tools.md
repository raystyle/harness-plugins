# tlm references

## 查询工具优先级(实测,2026-12-05 二判)

openobserve MCP 的 SearchSQL **吞 type 参数**——传 traces 也路由 logs 流(服务端 flight 日志实证:恒查 default/logs),MCP 面查 traces = 恒 0 hits。工具选择:

| 查什么 | 首选 | 备注 |
|---|---|---|
| SQL 聚合(logs/metrics) | `SearchSQL`(MCP) | 正常 |
| 字段/类型 | `StreamSchema`(type: traces) | schema-first 第一步 |
| **traces 检索** | **REST `_search?type=traces`**(URL 参数非 body) | MCP 路由缺口;程序化道走 REST/mcp2cli |
| 最近 span 列表 | REST 同上,SQL `ORDER BY _timestamp DESC` | `GetLatestTraces` 已退役 |

## traces 的 REST 道(正道)

```bash
curl -s "$OPENOBSERVE_URL/api/$OPENOBSERVE_ORG/_search?type=traces" \
  -H "Authorization: $OPENOBSERVE_AUTH_TOKEN" -H "Content-Type: application/json" \
  -d '{"query":{"sql":"SELECT service_name, operation_name, duration FROM \"default\" LIMIT 5","start_time":<µs 1h 前>,"end_time":<µs now>,"from":0,"size":5}}'
```

- `type=traces` 是 **URL 查询参数**,放 body 无效
- 窗口单位**微秒**(µs);OTLP payload 里是纳秒,两者差 1000 倍
- 程序化(脚本/CI)读遥测:mcp2cli 绑定 openobserve 后走同 REST 道

## ingest 校验

OTLP 发送返回 200 ≠ 可查。三个坑:

1. retention 拒过期时间戳(payload 过去年份 → 200 零落)
2. 查询窗单位错(秒/纳秒 → 与数据 µs 不交 → 0 hits)
3. 刚落未压实(~秒级可见延迟;StreamList storage_size 0 同理)

命中 `service_name='harness-call'` 即端到端通(实测 14 条 span 全落)。
降级道必须写明正道与原因(「自己的工具自己走」判例)。
