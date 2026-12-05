# 遥测程序化分析(mcp2cli 道)

CI/脚本/cron 里不进 MCP 会话也能查遥测:mcp2cli 已绑 openobserve(org `cc_telemetry`)。

## 绑定(一次性,已建)

`%APPDATA%\tsok\mcp2cli\config\configs\openobserve.yaml`:streamable_http → `http://lan-linux:5080/api/cc_telemetry/mcp`,Basic auth 头。`mcp2cli use openobserve` 切活。

## 调用形

```bash
mcp2cli invoke --capability SearchSQL \
  --args-json '{"request_body":{"query":{"sql":"SELECT event_name, count(*) AS n FROM \"default\" GROUP BY event_name","start_time":<µs>,"end_time":<µs>,"size":10}}}' \
  --json
```

- 嵌套对象参数必须用 `--args-json`(整 JSON 对象),`--arg k=v` 只吃标量
- 结果取 `data.result.structuredContent.hits`(或 content[0].text 再 json.loads)
- 退出码非零 = 调用失败(CI 可判);`--non-interactive` 加上防挂起
- 能力发现:`mcp2cli invoke --capability tool_search --args-json '{"query":"search"}'`

## 典型查询(RSI 量化/loop AB 的 B 侧数字)

```bash
# token 花销按仓
SELECT project, sum(cast(input_tokens as double)) AS in_tok FROM "default" WHERE event_name='api_request' GROUP BY project
# 错误率
SELECT event_name, count(*) AS n FROM "default" WHERE event_name LIKE '%error%' GROUP BY event_name
# prompt 全文搜索(对话历史)
SELECT prompt_text FROM "default" WHERE event_name='user_prompt' AND str_match(prompt_text,'关键词')
```

## 判例

- mcp2cli 对 OO 的 DiscoverResult 版本不符会回落 2025-11-25 握手(日志 warn 正常)
- org 切换 = 改 yaml 里 endpoint 的 org 段(default ↔ cc_telemetry)
- traces 检索的 MCP type 缺口对 mcp2cli 同样存在——traces 走 REST `?type=traces`
