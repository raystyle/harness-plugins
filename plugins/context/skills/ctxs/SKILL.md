---
name: ctxs
description: Search and replay finished requests and past conversations. Lists request headers (time, model, tokens, duration, request_id), replays a single request in full with keyword context windows, or full-text searches across requests. Use when the user says 上次请求、历史对话、查记录、单请求全文、跨请求搜索、last request、transcript search、token cost. Do not use for the current screen (use hc read) or room history (use streams ls).
---

# ctxs — 检索历史对话与已结束请求

回答"之前那个请求干了什么":查请求头行、回放单请求全文、跨请求全文搜索。连接失败时查 `~/.ctx/reader.env` 四变量(CTX_URL/CERT/KEY/CA,mTLS 直连,ssh 隧道兜底);底层是 ClickHouse(gateway_request 索引 + gateway_log 正文)。

## 命令

```bash
ctxs ls [agent] [--limit N] [--since <ts>] [--before <ts>]
                                # 请求头行;时间窗直裁分区,翻页找目标日用
ctxs ls <request_id> [--around <词>] [--window N]
                                # 单请求全链;--around 只出命中块加邻块 N
ctxs search <词> [--term <词>]... [--limit N] [--days N] [--since <ts>] [--before <ts>]
                                # 跨请求全文,多词 OR,每行带命中片段
```

## 结果解读

- 窗口:头行 365 天、正文 180 天;词至少 2 字符(UTF-8 计)
- request_id 从 `ls` 尾列或 `search` 首列取
- 「头行:未落」是正常降级非 not_found;空表带表头即连接通
- `--days` 扫描窗默认 1 天(慢查询防护),宽窗用 `--since/--before` 分片

## 示例

```bash
ctxs ls
ctxs ls 0192a0f0-xxxx --around "挂死" --window 1
ctxs search "panic"
```

## 边界

- 实时屏走 `hc read`;ctxs 只管已结束请求
- 语料批量导出走 ClickHouse 直连(片段面不管)
- 旗标全集以 `ctxs --llms` 为准(真源在 agent-primitives 仓)
