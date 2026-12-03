---
name: runtime
description: Deep runtime environment audit and cleanup for the local machine (Windows-focused, three-shell). Five faces: environment variables (registry Machine/User both), PATH segments (dead dirs, dupes, ghost entries), shell profiles (bashrc/bash_profile, PowerShell 5/7 profiles), tool caches (fnm multishells, pip cache, etc.), and runtimes.json manifest cross-check. Produces a findings report with a cleanup verdict table BEFORE touching anything — registry/profile changes always require explicit user approval. Use when the user says runtime 检测、环境审计、清理 runtime、PATH 清理、环境变量分析、profile 分析、powershell profile、本机环境乱、检查环境. Do not use for project dependency setup (per-repo), LSP health (runtime-detect hook), or production telemetry (tlm).
---

# runtime — 本机运行时环境深度审计与清理

config 插件 runtime-detect hook 管"开工即知有什么"(SessionStart 快探测);本 skill 管**深度治理**:五面盘账 → 报告 → 裁定 → 动手。与快探测分工:hook 是清单,本 skill是清治。

## 红线(动手前)

- **注册表 PATH / shell profile 属用户系统面:先出报告,等明确批准,再动**。批准粒度 = 报告里的动作编号(用户说"1、2、4"就是只动这三项)
- 动前备份:`~/.bashrc`、注册表 User PATH 导出文本,存项目或 job tmp
- 注册表用 `[Environment]::SetEnvironmentVariable('Path', …, 'User')` 注册表法,**不用 setx(1024 截断)**
- Machine 面不动(系统级,需管理员,风险高收益低)

## 流程控制(harness-call flow)

`harness-call flow start runtime` → 五面各 done(survey/paths/profiles/caches/report)→ 全绿收轮。模板在 `.claude/evo.json` flows.runtime。

## 五面审计

### ⓪ winget 前置(Windows 面,最先确认)

```powershell
winget --version   # 缺位 = 先补:App Installer(Microsoft Store / https://aka.ms/getwinget)
```

winget 是 Windows 装/修**主道**;Scoop 是补充道(winget 无此包/要单文件绿色版时,装位 `~/scoop`,shims 自动进 PATH)。装/修查询顺序:`winget search` → 无果才 `scoop search`(双包管理器并存是 PATH 负担,本机以 winget 优先收敛)。缺 winget 时:报告置顶红项,修复它之前其他缺装项只报不装。

### ① 环境变量(注册表双面)

```powershell
[Environment]::GetEnvironmentVariable('Path','Machine') -split ';'
[Environment]::GetEnvironmentVariable('Path','User')   -split ';'
```

查:段数(双面各多少)、幽灵值(指向不存在目录)、双面重复。

### ② PATH 段(bash 视角 + 注册表视角)

```bash
echo "$PATH" | tr ':' '\n' | awk '!seen[$0]++'          # bash 活动面去重
# 死段:
echo "$PATH" | tr ':' '\n' | while read -r p; do [ -e "$p" ] || echo "DEAD: $p"; done
```

查:**死段**(目录不存在)、**重复段**、**幽灵形**(Windows 反斜杠段混进 bash PATH——bashrc 用错引号形 export 的典型伤,一条 Windows 形路径会被切成两个死段)。

### ③ shell profile(bash + PowerShell 双版)

- `~/.bashrc` / `~/.bash_profile`:逐行看 PATH export 形(MSYS 必须 `/d/...` 正斜杠)、eval 块的命令是否还存在(工具已卸但 eval 残留 = 每次开壳白 fork)
- PS7 `Documents\PowerShell\Microsoft.PowerShell_profile.ps1` + PS5 `Documents\WindowsPowerShell\...`:双版本一致性(版本管理器注入写法)、过期旗标清理
- 验证:`pwsh -Command "exit 0"`(带 profile 全载)+ PSParser tokenize 0 错

### ④ 工具缓存堆积

- `fnm_multishells`(会话 shim,数千个正常,清不清用户定)
- pip/uv/npm cache 体积(`du -sh`)——只报体积不自动清

### ⑤ runtimes.json 对账(与本仓 config 插件交叉)

插件自带清单 `plugins/config/runtimes.json`(部署位 `~/.config/harness-plugins/runtimes.json`)逐项 `command -v`:活/未装对账。**未装是合法态**(清单本就是全量探测表);异常 = 装了但探测不到(PATH 段缺失——修 PATH 而不是改清单)。

## 报告形(动手前必出)

| 编号 | 问题 | 位置 | 修法 | 批 |
|---|---|---|---|---|
| A1 | 幽灵 PATH 段 | .bashrc:3 | 改 MSYS 形/删 | ☐ |

表尾列缓存堆积与不动项(明示"盘到但未动")。用户批准 → 执行 → **验证闭环**:新开 login shell 复查幽灵/死段/重复清零;注册表 diff 前后段数对账。

## 边界

- 只治理本机用户面;Machine PATH/系统服务不动
- 项目内依赖(node_modules/venv)不归本 skill——那是项目事
- LSP 健康告警是 runtime-detect hook 的 HEALTH_PROBES 面,不重复
- Windows 装包:winget 主道、Scoop 补充道(装位 `~/scoop`,shims 用户级不污染注册表);choco 第三道不引入
