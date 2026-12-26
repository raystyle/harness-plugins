---
type: Repo
name: anthropics/claude-agent-sdk-python
role: reference
PITFALL:
  - "[[Pitfall/sdk-eval-vs-plugin-eval]]"
---

CC 官方 Python SDK(claude-agent-sdk 0.2.205)。skill 触发回归的评估面。

## 定位

CC 官方 Python SDK(claude-agent-sdk 0.2.205,PyPI)。异步 query() 开会话,AssistantMessage 里 ToolUseBlock(name="Skill", input.skill 匹配)即 skill 触发信号——与 claude plugin eval 的 tool_used grader 同源信号,但两套评估互不读取。

## 贡献

本仓用途:harness-bus/scripts/skill_trigger_eval.py(23KB uv PEP 723 脚本)做 skill 触发回归:setting_sources/skills/tools 参数隔离,免污染主会话,dry-run 验证通过。
