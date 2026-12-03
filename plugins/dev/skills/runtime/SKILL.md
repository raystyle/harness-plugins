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

## 脚本体系(三件,各司其职)

| 脚本 | 职责 | 用法 |
|---|---|---|
| `runtime-audit.sh` | **doctor/审计**:五面探测 → FAIL 清单 → `--fix` 幂等治理 → 终验 PASS/FAIL(先例 mise doctor:check+fix 分离) | `bash runtime-audit.sh [--fix]` |
| `bootstrap-agent-runtime.sh` | **安装部署**:全量装(rust/go/uv/node/五原语/镜像);三平台分支(apt/brew/Windows);镜像自适应(官方可达不切) | `bash bootstrap-agent-runtime.sh [--SkipVS]` |
| 升级道(内置于各运行时) | rust=`rustup update` · uv=`uv self update`+`uv python install` · node=`brew upgrade`/Nodesource 重跑 · 五原语=`uv tool upgrade` | 按运行时 |

升级/版本切换策略(用户裁定):node 单版本直装(fnm 全平台退役);python 多版本走 uv(uv python pin);rust 多版本走 rustup toolchain。**rc/环境变量/双头冲突(fnm vs 系统node、~/.local/bin 旧 agent vs /usr 新装)由 doctor 面检测裁定**,不硬装。

LAN 实装判例(2026-12-03 四端):

- grok update 装新后旧壳仍报旧版:直接 ~/.grok/bin/grok --version 验( shell hash 缓存)
- dotnet:官方 dot.net/v1/dotnet-install.sh --channel 8.0(Windows winget SDK10 与 LAN SDK8 并存合法);装完 rc 补 ~/.dotnet PATH
- npm -g 权限:Linux prefix=/usr 需 sudo env PATH=$PATH npm(sudo 直接丢 PATH);mac EACCES = ~/.npm 深层 root 件,sudo find chown 归主
- bun 慢链:npmmirror 二进制 registry.npmmirror.com/-/binary/bun/bun-v<ver>/bun-linux-x64.zip(带版形,latest 形 404)
- **旧副本遮蔽**(版本对不上先查这个):`~/.local/bin` 里 10 月旧二进制遮新装位——mac 判例 codex/kimi/pi 三连遮(/opt/homebrew/bin 新位);linux 判例 grok 1.0.50 遮 1.0.100。修法:rm 旧 shim → 新位验版本 → 新位不在默认 PATH 就补 rc(linux grok ~/.grok/bin 补 bashrc)
- 版本验证铁律:`command -v` 定位 + 二进制全路径 `--version`,不信 shell 缓存(同判例第一行)

## 流程控制(harness-call flow)

`harness-call flow start runtime` → 五面各 done(survey/paths/profiles/caches/report)→ 全绿收轮。模板在 `.claude/evo.json` flows.runtime。

## 五面审计

### 0. winget 前置(Windows 面,最先确认)

```powershell
winget --version   # 缺位 = 先补:App Installer(Microsoft Store / https://aka.ms/getwinget)
```

winget 是 Windows 装/修**主道**;Scoop 是补充道(winget 无此包/要单文件绿色版时,装位 `-ScoopDir` 指定根,本机 D:\agent-runtime\scoop)。winget 实操判例(三修沉淀):

- **不钉 `--scope user`**:域序默认 user 优先、无则 machine 回退(官方 Settings.md);node/gsudo 等只有 machine MSI,钉 user = "找不到适用的安装程序"
- **silent 必须**:MSI 向导弹窗会卡死无头跑(后台假活)
- **不全局提权跑 winget**:admin 会丢 per-user 源(#3303/#1452);失败包用 gsudo 单包重试
- **幂等判据用 `winget list --id`**:装完当前进程 PATH 不刷新,Get-Command 判"未装"假红
- 缺 winget 时:报告置顶红项,修复它之前其他缺装项只报不装

### 1. 环境变量(注册表双面)

```powershell
[Environment]::GetEnvironmentVariable('Path','Machine') -split ';'
[Environment]::GetEnvironmentVariable('Path','User')   -split ';'
```

查:段数(双面各多少)、幽灵值(指向不存在目录)、双面重复。

### 2. PATH 段(bash 视角 + 注册表视角)

```bash
echo "$PATH" | tr ':' '\n' | awk '!seen[$0]++'          # bash 活动面去重
# 死段:
echo "$PATH" | tr ':' '\n' | while read -r p; do [ -e "$p" ] || echo "DEAD: $p"; done
```

查:**死段**(目录不存在)、**重复段**、**幽灵形**(Windows 反斜杠段混进 bash PATH——bashrc 用错引号形 export 的典型伤,一条 Windows 形路径会被切成两个死段)。

### 3. shell profile(bash + PowerShell 双版)

- `~/.bashrc` / `~/.bash_profile`:逐行看 PATH export 形(MSYS 必须 `/d/...` 正斜杠)、eval 块的命令是否还存在(工具已卸但 eval 残留 = 每次开壳白 fork)
- PS7 `Documents\PowerShell\Microsoft.PowerShell_profile.ps1` + PS5 `Documents\WindowsPowerShell\...`:双版本一致性(版本管理器注入写法)、过期旗标清理
- 验证:`pwsh -Command "exit 0"`(带 profile 全载)+ PSParser tokenize 0 错

### 3-B. PowerShell 双壳策略(pwsh 优先)

官方 side-by-side 设计(MicrosoftDocs/PowerShell-Docs 迁移指南):双壳独立路径/独立 PSModulePath/独立 profile 是设计内行为;**PS7 的 PSModulePath 含 5.1 路径(前向),5.1 不含 PS7 路径——5.1 看到 PS7 模块 = 会话环境污染**(子进程继承 PS7 的 PSModulePath 所致,spawn 面修)。

- **pwsh 优先 = 默认敲 pwsh + 工具链 spawn pwsh**,不覆盖 powershell.exe 别名(官方不推荐);Windows Terminal 默认 profile = PowerShell 7
- **spawn 纪律**:脚本/工具一律 `pwsh -NoProfile`;确需 5.1 专项模块时在 PS7 内 `Import-Module -UseWindowsPowerShell`,不开 5.1 交互面
- **模块安装纪律**:第三方模块只装 PS7 user 位(`Documents\PowerShell\Modules`);PS5 user 位保持空(系统件 PackageManagement 1.0.0.1 等不动)
- **PSModulePath 健全**:双壳各查 `$env:PSModulePath -split ';'`——5.1 会话里出现 PS7 路径即污染,修 spawn 面(干净环境启动)而非改路径
- 模块版本影子(PS7 看见同名多版)是路径链自然结果,PS7 取最高版正常;不动系统目录

### 4. 工具缓存堆积

- `fnm_multishells`(会话 shim,数千个正常,清不清用户定)
- pip/uv/npm cache 体积(`du -sh`)——只报体积不自动清

### 5. runtimes.json 对账(与本仓 config 插件交叉)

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
