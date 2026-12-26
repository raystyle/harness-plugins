---
type: Repo
name: anthropics/claude-code-binary
role: reference
---

官方原生发行版 claude.exe(2.1.337)。文档缺位时的实证富矿:抽二进制字符串直接读内部语义。

## 定位

官方原生发行版 claude.exe(2.1.337,~380MB PE 单文件,~/.local/bin/claude.exe)。对二进制抽可打印字符串直接读内部语义。

抽出的关键事实(带原文字符串佐证):
- "Durable jobs that were saved to .claude/scheduled_tasks.json survive session restarts" + "By default (durable: false) nothing is written to disk" —— cron 落盘语义
- "use it and not an edit of .claude/scheduled_tasks.json, which does not hold session-only jobs" —— CronList 权威性
- "has a loop-tasks file at ${e.path}" + "/.claude/loop.md" —— loop 文件名约定
- "Scheduled ${d.id} ${d.humanSchedule}" —— 任务面板 UI 字段名

## 贡献

Goal/Cron 行需求的全部落盘语义来源:①durable cron 落项目 scheduled_tasks.json(tasks: id/cron/prompt/recurring/durable);②session-only cron 纯内存不落盘;③goal = TaskCreate 任务落 ~/.claude/tasks/<sessionId>/<n>.json;④loop.md 存在即 loop 模式。

## 裁定

方法论结论:抽串拿静态语义碎片(带原文字符串佐证),动态行为(如 checkpoint 触发条件)拿不到;需落盘文件交叉验证。适合官方文档滞后于二进制迭代时的快速实证。
