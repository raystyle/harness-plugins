---
paths:
  - "crates/harness-call/src/**"
---

# harness-call Rust 面

## 纪律

- hook 面 fail-open 是铁律:任何内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用(先例:stackfoundry hook-path exit-0 规则;本仓 hookctl.rs 判例)
- 短命 CLI 不引 OTel SDK 全家:批量后台导出与进程生命周期错配(先例:nbari/cron-when 5s flush 超时);遥测走 telemetry.rs 手写 OTLP json 一条一发
- 新子命令三件套:main.rs 摊平直达分支(无大命令前缀)+ telemetry::start 埋点(exit 属性)+ release 自家命令 bump
- relations 新门先造违例确认能红再绿;门实现进 evo/relations.rs 声明式,零硬编码项目路径
- cargo test 与 harness-call lint 六面连跑;workspace target 在仓根(非 crate 内——setup 曾因此找不到产物)
