---
type: Requirement
created: 2026-12-26
name: statusline-goal-cron-display
status: decided
title: 状态栏显示 goal 与 loop 即 cron
EXPOSES:
  - "[[File/statusline-goal-cron-data-sources]]"
FOUND_IN:
  - target: "[[Repo/Alexander-Prime/claude-todo-statusline]]"
    why: 唯一 todos 状态栏先例
  - target: "[[Repo/anthropics/claude-code-binary]]"
    why: 官方二进制逆向:cron/loop 数据源实锤
---

需求:状态栏显示 goal(会话任务)与 loop/cron(定时任务)。数据源三路并查后实锤,harness-line 0.5.0 落地。

## 背景

已有 cron_line 读 .claude/scheduled_tasks.json 但该文件不存在(后实锤:CronCreate 默认 durable:false 纯内存,文件不存在是正常的),goal 无实现,数据源不明。

## 方法

三路并查:①gh search 全域同类(头部四家 CCometixLine/best-claude-hud/statusline-pro/nilbuild 全无 goal/cron/todos 段,唯一先例 Alexander-Prime/claude-todo-statusline);②克隆先例读源码(自建 todos md 而非 CC 原生存储);③对官方 claude.exe(2.1.337)抽字符串——文档缺位时的兜底实证法。

## 构成

先例仓 ×3(claude-code-binary/claude-code/Alexander-Prime)+ 数据源总汇 File(statusline-goal-cron-data-sources)。与主研究树(harness-plugins-repo-research)共享 claude-code 系节点。

## 裁决

goal 走 CC 原生任务落盘直读(载荷自带 session_id,零新依赖),否决 todo-statusline 自建 md 路线;cron 行已对,加 loop.md 探测。实现 = harness-line 0.5.0(49f1a16)。
