---
paths:
  - "plugins/*/skills/*/scripts/**"
  - "plugins/*/skills/*/*.py"
---

# skill 捆绑脚本面

## 纪律

- 配套脚本变更跑其 skill 的验收环:views_check/views_sync 变更走 herdr-app check 实弹(标准形见 views-dev skill);不跑本仓 cargo 面
- 脚本属宿主 skill 的 references/ 性质:改动随 skill 走 harness-call release 四面同步
- Python 侧:零第三方依赖(标准库),Python ≥3.10
