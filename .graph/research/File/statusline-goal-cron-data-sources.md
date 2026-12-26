---
type: File
name: statusline-goal-cron-data-sources
---

三数据源最终裁定(goal/cron/loop 全景,Goal/Cron 行需求的产出总汇)。

## 机制

①GOAL:载荷自带 session_id → 直读 ~/.claude/tasks/<session_id>/<n>.json(id/subject/description/activeForm/status)。实见 completed + in_progress 两态,每任务一文件。②CRON:durable 任务在项目 .claude/scheduled_tasks.json(tasks: id/cron/prompt/recurring/durable)。关键陷阱:CronCreate 默认 durable:false 纯内存,文件不存在 ≠ 没有任务;session-only 任务只有转录痕迹,CronList 是唯一权威面,statusline 只能显示 durable 的。③LOOP:.claude/loop.md 存在即 loop 模式;无 interval 的 loop 走 ScheduleWakeup 动态自调度,不落盘,状态栏不可见。

## 角色

实现优先级裁定:goal = 载荷+落盘(零新依赖)> cron = scheduled_tasks.json > loop.md 探测。已落地 harness-line 0.5.0(49f1a16),三场景实弹验证。
