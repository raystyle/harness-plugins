# herdr — herdr 官方 SKILL 收录插件

herdr-core(hc 终端编排)与 herdr-app(窗口面)两份官方 SKILL 逐字收录,另含本仓自写的 herdr-ops / herdr-chat / herdr-dev 三 skill。

## skill 一览

| skill | 来源 | 用途 |
|-------|------|------|
| herdr-core | 官方原文 | hc 编排:委派任务、后台任务/服务、跨机;终端编排一律走 hc,不走自有子代理工具 |
| herdr-app | 官方原文 | 窗口面:spaces/tabs/panes 显示与排布,herdr-app 命令驱动用户看的窗口 |
| herdr-ops | 本仓自写 | 工作台操作布局:空间/tab/窗格/子窗口浮层/窗口树六原语的命令与形成条件(--parent 铁律),远程工作台嵌入,实测配方 |
| herdr-chat | 本仓自写 | agent 跨工作台交流:hc send/wait 报告回路 + streams 流共享频道多 agent 群聊 + files/pipes 按消息性质分流 |
| herdr-dev | 本仓自写 | mods 与 layout 开发规范:views mod 四条铁律 + layout 克隆改造道 |

官方原文逐字收录:运行时手册以 `hc --skill` / `herdr-app --skill` 为准(skill 只是路由面)。views-dev 脚本需 Python ≥3.10(`uv run` 或 `python3`)。
