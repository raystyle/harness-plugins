# evo — 进化循环插件(递归自进化的三个步骤)

三步形成**递归自进化**循环:每轮产物(spec 规则、refine 改进、adr 决策)都是下一轮的输入——规则约束实现,实现被审查改进,改进的决定重新立项。

| skill | 用途 |
|-------|------|
| adr | 需求驱动先例实现:理解需求 → gh-mcp 三层检索(项目/代码/坑史)→ 坑清单 → 对照先例实现 → 决策留档 |
| spec | 规则规范(RFC):每代码文件对齐 rule;覆盖盘点 → 先例对照起草 → 渐进格式 → 三线持续改进 |
| refine | 存量改进:现状盘点 → 先例长处/不足对照 → 差距三档(吸收/改进/自创)→ 换新落地 + 基线对比 |
| gov | 治理消融(驱动器):按插件形态盘点→基线→接线→对拍→消融;hook/文档/结构三面;驱动三流程落地到目标项目 |

**子 agent 四角色**(agents/,生态同官方 feature-dev 形——编排住各 skill 流程控制节,agent 只带角色纪律):

| agent | 角色 | 面貌 |
|-------|------|------|
| impl | 执行者 | 写工具全量 + isolation: worktree;参照主动查(仓内同形 > gh-mcp 先例 > vault > servo-fetch 网页) |
| verify | 验证裁判 | 只读 + openobserve 遥测取证;作者回报 = untrusted;三态裁定 + detected_by |
| judge | 评估裁判 | evals 判分:确定性断言先跑、二元判、判不了标 not_judged;可 gh-mcp/servo-fetch 外查先例 |
| consult | 顾问 | advisory-only;先例出处主动查(gh-mcp/vault/servo-fetch),无出处降级直觉项 |

**skill-eval 工作流**(workflows/skill-eval.js):全部 skill 的 evals 批量判分——每 skill 一个 judge 子 agent、schema 结构化回传、汇总是/否/无法判定计数。触发:明说"跑 skill eval 批量"或 `/evo:skill-eval`。

循环链(单行流程):gov 外圈启动(治理消融铺路,目标项目首次接入)→ adr 内圈启动(每个需求落地 = 发令枪)→ 产新代码 → spec 规则查漏(回验节拍:paths 触碰/纠正再现/周期 30 天)→ 规则约束 → refine 存量改进(基线锚回验)→ 方向性决定回留档 → 下一圈 adr。

## gov 驱动三流程

gov 治理消融是循环的**驱动器**:目标项目的本地重合工具被消融统一到插件体系后,adr/spec/refine 三流程在该项目落地运行——治理先铺路,循环再自转(gov 治理消融铺路,目标项目接入插件体系,adr → spec → refine 递归自进化循环自转)。

## 依赖面

- 工具:`harness-call trace/graph/flow/lint`(config 插件)+ git
- 研究:gh-mcp(context 插件)
- 决策留档:brain-md vault(brain-md skill,context 插件)——流程编排走 flow,内容零 db
