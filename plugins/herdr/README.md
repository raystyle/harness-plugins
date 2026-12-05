# herdr — herdr 官方 SKILL 收录插件

herdr-core(hc 终端编排)与 herdr-app(窗口面)两份官方 SKILL 逐字收录,另含本仓自写的 herdr-ops / herdr-dev 两 skill;herdr-chat 已并入 herdr-core(agent 跨工作台交流配方附于手册后)。

## skill 一览

| skill | 来源 | 用途 |
|-------|------|------|
| herdr-core | 官方原文+自写交流节 | hc 编排:委派任务、后台任务/服务、跨机;终端编排一律走 hc;附 agent 跨工作台交流配方(hc send/wait 回路 × share 四原语留痕分流、streams 群聊频道) |
| herdr-app | 官方原文 | 窗口面:spaces/tabs/panes 显示与排布,herdr-app 命令驱动用户看的窗口 |
| herdr-ops | 本仓自写 | 工作台操作布局:空间/tab/窗格/子窗口浮层/窗口树六原语的命令与形成条件(--parent 铁律),远程工作台嵌入,实测配方 |
| herdr-dev | 本仓自写 | mods 与 layout 开发规范:views mod 四条铁律 + layout 克隆改造道 |

官方原文逐字收录:运行时手册以 `hc --skill` / `herdr-app --skill` 为准(skill 只是路由面)。views-dev 脚本需 Python ≥3.10(`uv run` 或 `python3`)。
