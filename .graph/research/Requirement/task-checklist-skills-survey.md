---
type: Requirement
created: 2026-12-26
name: task-checklist-skills-survey
status: decided
title: 任务/清单类工具的 skill 先例
FOUND_IN:
  - target: "[[Repo/classmethod/tsumiki]]"
    why: TaskCreate/TodoWrite 用法先例
  - target: "[[Repo/srid/emanote]]"
    why: TaskCreate/TodoWrite 用法先例
  - target: "[[Repo/vladikk/modularity]]"
    why: TaskCreate/TodoWrite 用法先例
---

CC 生态任务/清单执行类 skill 先例调查:按清单执行任务的 skill 存在,三个成熟形态。

## 背景

用户诉求:gh 研究 claude code 类似工具有没有按清单执行任务的 skill。已测通 task 工具全链路(CLAUDE_CODE_ENABLE_TASKS=1),想知道生态里有没有现成的「任务/清单执行」 skill 形态。

## 方法

gh 三层搜:repos 搜 checklist/todo/task skill(索引仓无);code search 搜 SKILL.md 里用 TaskCreate/TodoWrite 的仓(命中 10+);深读头部三家源码(ralph/tsumiki/modularity)。

## 构成

三先例仓(srid/emanote ralph 循环 + classmethod/tsumiki dev-run 编排 + vladikk/modularity 六步清单)+ 生态面确认(索引仓 VoltAgent/awesome 无现成「任务清单执行」通用 skill,code search 命中 10+ 仓为各自工作流内嵌用法)。

## 裁决

有 skill,三个成熟形态:①简单形(modularity):allowed-tools 声明 + 固定步骤 TaskCreate 追踪;②循环形(ralph):N 任务并行 tool_use 块一次性种子化(单次模型往返),循环纪律配 TaskCreate 进度;③编排形(tsumiki):任务文件化(status/dependencies)+ 依赖检查 + 子代理委派(子代理无 Task 工具,主会话管理清单)。我们刚才的 3 任务测试即简单形;要上编排形可参照 tsumiki 模板。
