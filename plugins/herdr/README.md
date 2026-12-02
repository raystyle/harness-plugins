# herdr — herdr 官方 SKILL 收录插件

herdr-core(hc 终端编排)与 herdr-app(窗口面)两份官方 SKILL 逐字收录,另含本仓自写的 views-dev(views mod 开发规范)。

## skill 一览

| skill | 来源 | 用途 |
|-------|------|------|
| herdr-core | 官方原文 | hc 编排:委派任务、后台任务/服务、跨机;终端编排一律走 hc,不走自有子代理工具 |
| herdr-app | 官方原文 | 窗口面:spaces/tabs/panes 显示与排布,herdr-app 命令驱动用户看的窗口 |
| views-dev | 本仓自写 | views mod 开发与安装规范(herdr-app 数据面板,任意项目自持),配套 views_check / views_sync 检测装卸脚本 |

官方原文逐字收录:运行时手册以 `hc --skill` / `herdr-app --skill` 为准(skill 只是路由面)。views-dev 脚本需 Python ≥3.10(`uv run` 或 `python3`)。
