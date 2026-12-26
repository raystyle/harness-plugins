---
type: Pitfall
name: statusline-payload-schema
---

症状:statusline 显示空行/全 0;或 MCP serve 注册后连接失败 CONNECTION_CLOSED。

## 根因

statusline stdin 载荷字段无官方文档,猜字段名必踩全空行。实抓对齐(HC_DEBUG=1 转储)后的真 schema:model 是对象(.display_name);context_window.current_usage.input_tokens/context_window_size/used_percentage(f64);cost.total_duration_ms;workspace.current_dir/transcript_path/session_id 顶层字符串。

第二坑(同型连犯两次):MCP serve 注册面误入 CLI 查询面旗标——--markdown-body-properties(0.2.6)和 --checkpoint-interval-secs(0.2.2-0.2.4)都是 CLI 形旗标,放进 serve args 直接 spawn 失败。

## fix

HC_DEBUG=1 转储真实载荷对齐,不猜 schema;MCP 注册形逐旗实弹验证(每加一旗先跑通再入册),env 形优先于 CLI 旗标。

## 复发

第三犯(0.2.8):env 块整体重写时覆盖丢键(丢 RELATE_CHECKPOINT_INTERVAL_SECS,checkpoint 停摆,实弹发现:WAL 写入但 checkpoint_lsn 不前进)。同族根因:配置块改动不做全量 diff 核对。
