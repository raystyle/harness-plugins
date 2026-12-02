# harness-plugins — herdr 生态 harness 插件市场

> 一句话定位:Claude Code 插件市场仓 + Rust CLI 同仓 monorepo,接替 project-evo 的生态位。五插件:share(搬运四域)、context(对话历史 + 远程 MCP 双子 gh-mcp/openobserve)、herdr(官方 SKILL 收录 + views-dev)、config(开发环境面合一:dev-fix hook + statusline(Rust 单二进制 harness-call)+ 五 LSP)、dev(evo 八相进化循环)。原语命令 = [raystyle/agent-primitives](https://github.com/raystyle/agent-primitives)(uv 包 `agent-primitives`,五入口 files/streams/ctxs/ports/pipes);GitHub 检索 = [raystyle/gh-mcp](https://github.com/raystyle/gh-mcp)(uv 工具 `gh-mcp`,七只读工具)。

## 安装

```text
/plugin marketplace add raystyle/harness-plugins
/plugin install share@harness-plugins
/plugin install context@harness-plugins
/plugin install herdr@harness-plugins
/plugin install config@harness-plugins
/plugin install dev@harness-plugins
```

升级 = 刷新市场快照再逐插件 update(重启会话生效):

```text
/plugin marketplace update harness-plugins
/plugin update <插件>@harness-plugins
```

开发态(指向工作树,改动即生效,免推送):把 `marketplace add` 的源换成仓根路径,如 `/plugin marketplace add D:/repos/herdr-ccoe/harness_plugins`。

## 插件与 SKILL

| 插件 | skill | 做什么 | 何时用 |
|------|-------|--------|--------|
| share | `files` | 文件域:put 上架回内容哈希键 / get 取回 / send 留痕加知会 | 传文件、交付产物、取回共享时 |
| share | `streams` | 流域:room/dm/append/send,流即房间,fleet 回执主频道 | 交回执、广播、私信、回放续读时 |
| share | `pipes` | 实时字节域:start 起收听管道 / send 字节直通 | 实时转发日志流、连管道时 |
| share | `ports` | 端口映射域:serve 面板端口与服务映射 / fwd 本地转发 | 开端口转发、映射远端端口时 |
| context | `ctxs` | 对话历史域:请求头行 / 单请求全链 / 跨请求全文检索 | 查历史对话、回溯细节、跨请求搜索时 |
| context | —(远程 MCP `gh-mcp` + `openobserve`) | **gh-mcp**:只读 GitHub 检索七工具(search_repositories / search_code / search_issues / search_pull_requests / get_file_contents / get_issue / get_pull_request);**openobserve**:遥测查询分析(SearchSQL 查日志/指标/链路,GetLatestTraces)。两服务端点走 LAN 部署(ohmymcp fleet),Bearer/Basic 凭据环境变量注入 | 搜公开仓库、代码、issue/PR;evo 遥测分析时 |
| herdr | `herdr-core` | hc 官方 SKILL:常驻终端跑程序与 agent、子代理委派、消息等待读屏 | 委派任务、编排 agent、跨机操作时 |
| herdr | `herdr-app` | herdr-app 官方 SKILL:spaces/tabs/panes 显示与排布、mod/layout 开发 | 开空间分屏、驱动用户窗口、开发 mod 时 |
| herdr | `views-dev` | views mod(可关闭的工作台 pane)开发与安装规范,任意项目自持:四条铁律、命名防撞、数据道/视图道标准形、调试闭环、安装卸载;配套 `views_check.py`(环境检测 + 心跳诊断)与 `views_sync.py`(装/卸/对照) | 任何项目要开发、安装或排查自己的 views mod 时 |
| dev | `evo` | 八相进化循环:①需求 → ②自省(sessions/记忆)→ ③研究(**依赖 gh-mcp** 检索代码/库/bug/PR 先例)→ ④对比(吸收/改进/自创)→ ⑤-⑧ 改进·扫描·测试·验收(**图依赖咬合**:`evo graph deps` 反查,改一处对齐全部代码/测试/文档;**依赖 lint** 全项目对齐 + **依赖测试**暴露错误和告警)→ ⑨遥测(**依赖 OpenObserve** OTel 分析,数据回流下轮自省) | 需求驱动全项目换新、周期性体系升级、"evo 一轮"时 |
| config | —(hook+LSP+Rust) | 开发环境面合一:dev-fix hook(Windows 专属:bash-fix 编码/MSYS 路径/venv 前缀注入 + bash-hint 失败命令纠偏提示,Rust 单二进制 harness-call 派发,fail-open + 运行日志)+ statusline 状态栏(同二进制渲染,三平台,手动 setup 注入)+ runtime-detect(SessionStart 环境探测注入)+ session-archive(会话归档项目 .claude/)+ evo 工具(`harness-call evo trace/graph/lint`)+ 五 LSP(python/typescript/rust/go/powershell) | Windows 开发环境修复、状态栏、TS/JS/Python/Rust/Go/PowerShell 代码智能、体系进化 |

## 环境前提

- share/context 的命令须在 PATH(安装:`uv tool install git+https://github.com/raystyle/agent-primitives.git`,五命令 files/streams/ctxs/ports/pipes)
- config 的 statusline 需 Rust 工具链(`rustup` 装 cargo,Windows/macOS/Linux 三平台),构建由 setup.sh 自动完成;无 Rust 环境可投放预构建 `scripts/bin/harness-call`
- 引擎依赖按域:files/streams 骑 s5,pipes/ports 骑 tailcat,ctxs 骑 ClickHouse chdb llm 库(证书 `CTX_URL/CTX_CERT/CTX_KEY/CTX_CA`,ssh 道兜底);缺位时 structured error 指路
- context 插件两个远程 MCP(ohmymcp fleet 部署,lan-linux tailnet):
  - `gh-mcp`:`GH_MCP_HOST`(默认 100.64.0.4)+ `GH_MCP_BEARER_TOKEN`(预共享 token)
  - `openobserve`:`OPENOBSERVE_URL`(默认 http://100.64.0.4:5080,与官方 OpenObserve SDK 环境变量同名)+ `OPENOBSERVE_ORG`(默认 default)+ `OPENOBSERVE_AUTH_TOKEN`(`Basic <base64>`,SDK 同名)
  - 变量放 `~/.claude/settings.json` 的 `env` 里,不进本仓;未配置 token 时服务返回 unauthorized,插件面不炸
- 各语言项目遥测:OTel 标准 SDK(OTLP http/protobuf)推 OpenObserve,`OTEL_EXPORTER_OTLP_ENDPOINT=$OPENOBSERVE_URL/api/<org>`;ingest 凭据见 ohmymcp 仓 `services/openobserve/clients/otlp.env` 模板
- herdr 插件的 herdr-core / herdr-app 两份 SKILL 为官方原文逐字收录;运行时手册以 `hc --skill` / `herdr-app --skill` 为准(skill 只是路由面)。`views-dev` 为本仓自写,脚本需 Python ≥3.10(`uv run` 或 `python3`)
- 客户端:Claude Code(插件市场面)

## 结构

```text
.claude-plugin/marketplace.json   市场清单(五插件)
.github/workflows/build.yml       三平台 CI 矩阵(windows/macos/ubuntu)
Cargo.toml + Cargo.lock           仓根 workspace(monorepo:Rust CLI + 插件市场)
plugins/share/skills/             files / streams / pipes / ports
plugins/context/skills/           ctxs
plugins/context/.mcp.json         远程 MCP 双子:gh-mcp(Bearer)+ openobserve(OTel)
plugins/herdr/skills/             herdr-core / herdr-app(官方原文)+ views-dev(自写,含检测/部署脚本)
plugins/dev/skills/evo/            evo 八相进化循环 SKILL(独立 dev 插件)
plugins/config/runtimes.json      runtime-detect 探测清单(部署位 local 可覆盖)
plugins/config/scripts/           hook.sh(hook 派发薄壳 → bin/harness-call)
                                  + setup / setup-harness-call(部署器)
plugins/config/statusline/        harness-call Rust crate(仓根 Cargo workspace 成员):
                                  六行渲染 + hook 派发(bash-fix/bash-hint/
                                  runtime-detect/session-archive)+ evo 工具
                                  + 会话运行日志(~/.config/harness-plugins/state/)
plugins/config(LSP manifest)      五 LSP:typescript-language-server / ty /
                                  rust-analyzer / gopls / powershell(PSES)
```

statusline = Rust 单二进制 **harness-call**(0.3.0 起;monorepo:crate 在
`plugins/config/statusline/`,仓根 Cargo workspace)。装好插件后手动跑一次
`bash ~/.claude/plugins/cache/harness-plugins/config/<最新版本>/scripts/setup.sh`
(或在仓根 `CLAUDE_PLUGIN_ROOT` 指插件目录跑):cargo 构建 → 二进制落
`~/.config/harness-plugins/bin/harness-call`(统一无后缀名,三平台一致)→ 部署稳定
渲染入口 `harness-call-render.sh` 并把 `statusLine.command` 指向它——入口与二进制
均不含版本号,**升版免改 settings**,升版后重跑 setup 即刷新。
渲染面:
六行 = 模型/Context/Time │ MCP │ LSP │ Git(含 `Tag: vX.Y.Z+N` tag 落后计数)│
Cron │ HOOK。HOOK 行合并态:静态三源清单为底,本会话跑过的叠 `✓/✗ 名 耗时`
(绿/红),未触发的 `◌ 名` 灰显——全貌恒在。git 状态 5s / tag 1h TTL 缓存,
MCP/LSP 60s 缓存;三平台(Windows/macOS/Linux)由 CI 矩阵把门
(.github/workflows/build.yml)。无 Rust 的机器可投放预构建二进制到
`scripts/bin/harness-call`(CI artifact 即产物)。

hook 面(Rust 接管):Windows 修复类(bash-fix / bash-hint)二进制
`cfg!(windows)` 守卫,macOS/Linux 静默放行零开销;三平台类(runtime-detect /
session-archive)恒跑。plugin.json 注册统一指 `hook.sh <name>` 薄壳,实现在
harness-call 单二进制内。bash-fix = chcp/UTF-8 环境前缀 + MSYS 路径保护 +
venv 条件激活;bash-hint = 反斜杠路径 / PowerShell 语法失败提示;
runtime-detect = SessionStart 探测 PATH 编程环境,additionalContext 注入
(agent 开工即知本机有什么,探测清单外置 runtimes.json,版本 6h 缓存);
session-archive = SessionEnd 会话归档(transcript 增量镜像到
`<项目>/.claude/sessions/` + INDEX.md,字节游标 + 前缀校验,
`HC_SESSION_ARCHIVE=0` 可关)。退出纪律(fail-open):内部错误/panic/未知载荷
一律 exit 0 空输出,绝不挡工具调用;每次运行落会话 jsonl
(`~/.config/harness-plugins/state/`),即状态栏 HOOK 行的数据源。二进制未部署
(setup 未跑)时 hook.sh 静默放行,首装窗口零伤害。

**升版纪律**:插件 manifest 任何实质变更(hook 名/注册面/描述)必须 bump
版本号再推——Claude Code 同版本号不重拉缓存。LAN 机各自
`claude plugin marketplace update harness-plugins && claude plugin update config@harness-plugins`。

evo 工具(`harness-call evo <子命令>`,三平台):
- `trace <session.jsonl> [--limit N]`:意图轨迹(CSI/OSC 剥离,四组数 + 每文件
  意图时间线)——八相循环②自省的数据面
- `graph [health|deps <路径>]`:事实源→派生物边表(项目自持 `.claude/evo.json`),
  STALE=0 才许验收——⑤-⑧ 四相图依赖咬合的把门器
- `lint`:标准四查(skills 头/sessions 对账/memory 指针/evo 配置)

config 插件五 LSP:typescript-language-server / ty(python)等同
anthropics/claude-plugins-official 挂载;rust-analyzer / gopls 同官方形;
powershell = PSES(GitHub release 包,`PSES_HOME` 定位,stdio)。

skill 均为薄壳:动词面 + 判读 + 示例,真源在 agent-primitives 仓(`--llms` 手册单源)。改动词面 = 先改 agent-primitives 再同步此仓 skill。
