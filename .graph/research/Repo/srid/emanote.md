---
type: Repo
name: srid/emanote
role: reference
---

Emanote 作者的仓,ralph skill:度量驱动循环的 TaskCreate 用法标杆。

## 定位

Haskell notebook 项目,但 .agents/skills/ralph/SKILL.md 是通用的度量驱动改进循环 skill(measure → profile → mutate → re-measure → commit)。haskell-flake 仓同款。

## 贡献

TaskCreate 用法精髓:「Seed TaskCreate list with N cycle tasks — emit all calls as parallel tool_use blocks in a single assistant turn, so the seed is one model round-trip, not N」——N 个任务一次性并行 tool_use 块种子化,省模型往返。循环纪律:一周期一变更、噪声阈值(<3% 不提交)、每次提交带指标、PR 描述内嵌度量表。

## 裁定

ADOPTS 模式:批量并行种子化 TaskCreate(我们刚才逐个建了 3 次,应一次消息内并行发);「任务清单=循环周期」的用法可直接用于我们的 bash skill 测试类场景。
