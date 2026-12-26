---
type: File
name: src/metrics/live.rs
---

CCometixLine 的实时指标面。持续态数据的桥路线参照。

## 机制

context 分解、正在运行的工具、agents 数——数据源是 companion 桥(桥文件)不是 statusline 载荷。因为 statusline 载荷每次渲染是无状态快照,拿不到「正在运行」这种持续态。

## 角色

与本仓对照:SKILL/Goal 行都走无状态路线(转录扫描+落盘直读),保持零中间件;若未来要显示实时运行态,此文件是桥路线参照。
