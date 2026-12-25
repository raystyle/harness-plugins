# Changelog

## harness-statusline

- **0.1.1** — setup crate 寻址三序:缓存安装态(无 crates/)回退 marketplace 克隆;无源码时沿用现有二进制并告警,不静默跳过(Mac 实弹:构建失败后部署位残留 0.8.4 旧件);shellcheck SC2086 修
- **0.1.0** — 第一个版本:statusline 渲染器(Model/Ctx 色阶条/Time/MCP/LSP/Git Tag+N/Dir/Cron/HOOK 行),setup 构建部署 harness-call 二进制 + statusLine 接线

## harness-bash-hooks

- **0.1.0** — 第一个版本:Bash hook 四注册(bash-fix Windows 盘符路径修复/tool-hint-post 提示/tool-hint-fail 修复提示/tool-hint-edit 注释纪律),派发由共享二进制 harness-call,fail-open;本地 debug 日志 HC_DEBUG=1
