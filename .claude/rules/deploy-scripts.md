---
paths:
  - "plugins/config/scripts/**"
  - "plugins/herdr/skills/views-dev/views_check.py"
  - "plugins/herdr/skills/views-dev/views_sync.py"
  - ".github/scripts/**"
  - "plugins/herdr/skills/views-dev/*.py"
---

# 部署与 skill 脚本面

## 纪律

- bash 幂等检查先 tr -d '
' 再 grep -qx(autocrlf 判例:本仓 .gitignore 曾重复 6 次)
- Windows 路径传参用盘符形 D:/…(MSYS 形 /d/ 传 node 报 Cannot find module)
- setup 检测附属工具:✓/✗ + 精确安装命令,检测不自动装(用户控制)
- workspace 布局:产物 target 在仓根(setup 曾钉 crate 内 target 找不到 exe);*.sh 一律 LF(.gitattributes 锁)
- views_check/views_sync 是 herdr 插件配套件:改动需 herdr-app check 实弹(标准形见 views-dev skill)
