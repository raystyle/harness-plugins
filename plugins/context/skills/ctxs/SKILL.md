---
name: ctxs
description: Search and replay finished requests and past conversations. Lists request headers (time, model, tokens, duration, request_id), replays a single request in full with keyword context windows, or full-text searches across requests. Use when the user says 上次请求、历史对话、查记录、单请求全文、跨请求搜索、last request、transcript search、token cost. Do not use for the current screen (use hc read) or room history (use streams ls).
---

# ctxs — 检索历史对话与已结束请求

回答"之前那个请求干了什么":查请求头行、回放单请求全文、跨请求全文搜索。连接失败时查 `~/.ctx/reader.env` 四变量(CTX_URL/CERT/KEY/CA,mTLS 直连,ssh 隧道兜底);底层是 ClickHouse(gateway_request 索引 + gateway_log 正文)。

**超时排障**:报"查询超时(ssh 道到 lan-linux)" = mTLS 直连没走通、落到 ssh 兜底且隧道慢。先重试一次(偶发抖动,直连实测 1.5s 命中);仍超时再验:9443 端口可达(PowerShell `Test-NetConnection 100.64.0.4 -Port 9443`)、服务端监听(lan-linux `ss -tlnp | grep 9443`,实测 mTLS 要求客户端证书——"certificate required" 告警属正常)、证书三文件在位。Windows curl 测 9443 会因 schannel 不认 PEM 报 000,**不代表服务不通**(ctxs 内部 rustls 认 PEM);用 ctxs 自身探测为准。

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

## 全文检索实测判例(ClickHouse 底层行为)

- **大小写敏感**:`GOVERNANCE` 只命中大写形,`governance` 只命中小写形。检索"零命中"先换大小写再判无记录
- **子串匹配,非分词整词**:前缀(`governanc`)、中缀(`ernance`)都能命中;连字符词(`harness-call`)整串命中。反向:搜 `call` 会命中所有含该子串的词,宽词噪声大,加长词更准
- **单个汉字可命中**(UTF-8 ≥2 字节即过门槛);中文短语按连续子串命中
- **多词 OR**:空格分列多词任一命中;精确交集无此形(多跑几轮单词再对 request_id 求交)
- **自会话回显实时入索引**:当前会话刚跑的命令与输出立刻可搜到——解读时排除本会话自身的 request_id,勿把回显当历史证据
- 片段面是 JSON 转义形(`\\n`),含引号/反斜杠的原文难以原样命中,搜普通词再定位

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
