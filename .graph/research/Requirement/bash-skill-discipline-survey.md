---
type: Requirement
created: 2026-12-26
name: bash-skill-discipline-survey
status: decided
title: bash skill 命令分类纪律对照
EXPOSES:
  - "[[File/claude-exe-monitor-semantics]]"
  - "[[Pitfall/monitor-lifecycle-boundary]]"
FOUND_IN:
  - target: "[[Repo/VoltAgent/claude-code-skills]]"
    why: 叙述纪律先例/生态空白确认
  - target: "[[Repo/appdevforall/CodeOnTheGo]]"
    why: 叙述纪律先例/生态空白确认
  - target: "[[Repo/questdb/questdb]]"
    why: 对立立场对照
  - target: "[[Repo/testng-team/testng]]"
    why: 同立场大仓先例+硬论据
---

对照业界同类 skill,校准 harness-bash 的 bash skill 命令纪律。

## 背景

用户诉求:gh 研究类似 skill 对照。已写 bash skill 0.2.0(阻塞/非阻塞分类、run_in_background、Monitor watch、有状态失败处理、Win 路径),需业界先例校准是否有漏有错。

## 方法

gh search 搜 CC 生态的 bash/命令纪律 skill(仓库+代码),重点:官方插件仓示例、社区 skills 集合(awesome-claude-code 类)、CLAUDE.md 模板;对照面:命令分类框架、后台执行指引、watch 形、状态恢复。

## 构成

五源:testng(同立场+600s clamp 硬论据)/questdb(对立立场:前台+长 timeout,REJECTED 但单调用并行 wait 技巧吸收)/CodeOnTheGo(叙述纪律)/VoltAgent+awesome×3(生态空白确认)/claude.exe 二进制抽串(Monitor 官方语义:输出选择纪律/自动停止反压力/生命周期边界)+ monitor-lifecycle Pitfall。

## 裁决

bash skill 0.2.0 核心立场被业界先例支持(run_in_background 路线,testng 同立场),生态空白确认(千级 skill 索引无同类)。校准四处:①600s timeout 硬顶+静默 clamp 论据入 skill;②Monitor 三分形态(一次性/已知终点/持续)与输出选择纪律(行动行≠报喜行,禁管道原始日志,过多自动停);③Monitor 生命周期边界(工作期间可靠,回复后随时停——长时监听走引擎会话形);④后台 agent 内不用 run_in_background,条件等待用前台有界 until。
