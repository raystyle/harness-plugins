---
type: Pitfall
name: sdk-eval-vs-plugin-eval
---

症状:skill 触发评估脚本通过了,实际使用中 skill 还是没触发(或反之)。

## 根因

三套 skill 评估互不读取:claude plugin eval(case.yaml)/skill-creator(evals.json)/SDK 脚本(skill_trigger_eval.py)。SDK 脚本量的是触发召回率,不评结果质量;plugin eval 评质量,不看触发。

## fix

触发用 SDK 脚本,质量用 claude plugin eval,分工清楚别混。

## 复发

任何「用错评估面」的场景:触发问题用 plugin eval 排查(找不到信号),质量问题用 SDK 脚本验证(通过但没解决问题)。分工:触发用 SDK 脚本,质量用 claude plugin eval。
