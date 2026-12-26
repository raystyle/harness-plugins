---
type: Repo
name: vladikk/modularity
role: reference
---

架构设计 skill,TaskCreate 6 步追踪的简单形。

## 定位

架构设计仓( Modular Design 作者),skills/design/SKILL.md 用 TaskCreate 跟踪 6 个设计步骤。

## 贡献

allowed-tools 显式声明 Read/Write/Edit/AskUserQuestion/TaskCreate/TaskUpdate;「Use TaskCreate to track these 6 steps: Understand the Requirements → Design the Modular Architecture → ... → Modularity Review」——固定步骤清单用 TaskCreate 逐个流转,无依赖无子代理,最简形态。

## 裁定

简单形参考:固定流程清单 + allowed-tools 声明——我们 bash skill 测试清单(建任务→逐个执行→验证 Goal 行)就是这形态。
