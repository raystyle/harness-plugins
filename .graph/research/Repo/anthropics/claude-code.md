---
type: Repo
name: anthropics/claude-code
role: reference
裁定: ""
PITFALL:
  - "[[Pitfall/mcp-spawn-env-path]]"
  - "[[Pitfall/statusline-payload-schema]]"
---

CC 主仓(⭐95k+)。工具契约第一实证源——文档永远滞后于实现。

## 定位

CC 主仓(⭐95k+)。工具契约第一实证源——文档永远滞后于实现,issue 搜索(18912/30893/18044)是主要挖掘面。

## 贡献

①skill 触发契约:issue 18912(Skill 工具 input 形)/30893(缺参报错)/18044(调用样例)——SKILL 行转录扫描依据;②statusline 载荷 schema:无文档,HC_DEBUG=1 实抓;③cron/goal 落盘语义:CLI 仓文档缺位,跨页到 claude-code-binary。
