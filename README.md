# harness-plugins — 私有 Claude Code 插件市场

harness-plugins 是一个私有 [Claude Code](https://code.claude.com/docs/en/plugins) 插件市场仓:八个插件覆盖多机协作、上下文检索、终端编排、开发环境、进化循环、运维治理、Office 文档与 MCP 注册,由一个 Rust 单二进制(harness-call)、一个上游 CLI(agent-primitives)和两个远程 MCP 服务(gh-mcp、openobserve)驱动。

| 插件 | 能力 |
|------|------|
| share | 多机协作四域原语:文件交付 / 持久流消息 / 实时字节管道 / 端口映射 |
| context | 对话历史检索(ctxs)+ 先例研究(gh-research skill)+ gh-mcp MCP(含 graph 知识图)|
| herdr | herdr-core / herdr-app 官方 SKILL 收录 + views-dev 数据面板开发规范 |
| config | statusline 状态栏 + 四 hook + 六 LSP + harness-call 工具箱(lint/graph/trace/adr/release/遥测)|
| evo | 进化循环:adr(先例实现)→ spec(规则规范)→ refine(存量改进)+ gov(治理消融驱动)|
| dev | lint(合规四道门)+ tlm(生产遥测)+ mcp2cli(CLI 使用)+ 自持 openobserve MCP |

上游依赖:[raystyle/agent-primitives](https://github.com/raystyle/agent-primitives)(uv 包 `agent-primitives`,五入口 files/streams/ctxs/ports/pipes)。远程 MCP:[raystyle/gh-mcp](https://github.com/raystyle/gh-mcp)(检索七工具 + graph 知识图三件套,[ohmymcp](https://github.com/raystyle/ohmymcp) fleet 部署)、openobserve(遥测查询,OTel)。

## 安装

```text
/plugin marketplace add raystyle/harness-plugins
/plugin install share@harness-plugins
/plugin install context@harness-plugins
/plugin install herdr@harness-plugins
/plugin install config@harness-plugins
/plugin install dev@harness-plugins
/plugin install evo@harness-plugins
/plugin install office@harness-plugins
/plugin install mcps@harness-plugins
```

升级 = 刷新市场快照再逐插件 update(重启会话生效):

```text
/plugin marketplace update harness-plugins
/plugin update <插件>@harness-plugins
```

开发态(指向工作树,改动即生效,免推送):把 `marketplace add` 的源换成仓根路径,如 `/plugin marketplace add D:/repos/harness-plugins`。

## 插件清单

八插件,能力面(skill / MCP / LSP / hook / 命令工具)分列,明细见各插件 README:

| 插件 | 版本 | 一句话 | 文档 |
|------|------|--------|------|
| [share](plugins/share/README.md) | 0.1.6 | 多机协作四域:files / streams / pipes / ports | [README](plugins/share/README.md) |
| [context](plugins/context/README.md) | 0.3.9 | 对话历史检索 ctxs + 先例研究(gh-research skill)+ gh-mcp 远程 MCP | [README](plugins/context/README.md) |
| [herdr](plugins/herdr/README.md) | 0.2.9 | herdr-core / herdr-app 官方 SKILL 收录 + views-dev | [README](plugins/herdr/README.md) |
| [config](plugins/config/README.md) | 0.3.26 | dev-fix hook + statusline(harness-call)+ runtime-detect + session-archive + 六 LSP + 工具箱 | [README](plugins/config/README.md) |
| [evo](plugins/evo/README.md) | 0.2.4 | 进化循环:adr/spec/refine 递归自进化三步 | [README](plugins/evo/README.md) |
| [dev](plugins/dev/README.md) | 0.8.2 | lint(合规)+ tlm(生产遥测)+ mcp2cli + 自持 openobserve MCP | [README](plugins/dev/README.md) |
| [office](plugins/office/README.md) | 0.1.0 | officecli 官方 SKILL 收录:docx/xlsx/pptx 三层操作(读→DOM→XML) | [README](plugins/office/README.md) |
| [mcps](plugins/mcps/README.md) | 0.1.0 | MCP 注册中心:gh-mcp + openobserve 远程注册(SKILL 分离,宿主插件) | [README](plugins/mcps/README.md) |

## 能力面汇总

| 面 | 清单 |
|------|------|
| skill(19)| share:files/streams/pipes/ports · context:ctxs/gh-research · herdr:herdr-core/herdr-app/views-dev · evo:adr/spec/refine/gov · dev:lint/tlm/mcp2cli · office:officecli |
| MCP(2)| gh-mcp(GitHub 检索 + graph 知识图)· openobserve(遥测查询)——注册面归 [mcps](plugins/mcps/README.md) 插件,均 [ohmymcp](https://github.com/raystyle/ohmymcp) fleet 部署 |
| LSP(6)| Python(ty)· TypeScript · rust-analyzer · gopls · PowerShell(PSES)· markdown(rumdl) |
| hook(4)| bash-fix(PreToolUse Windows 前缀)· bash-hint(PostToolUseFailure 纠偏)· runtime-detect(SessionStart 探测+健康告警)· session-archive(SessionEnd 归档) |
| 工具箱| harness-call:lint/graph/trace/adr/release + OTLP 遥测(HC_TELEMETRY 三态开关)|

## 环境前提

- share/context 的命令须在 PATH(安装:`uv tool install git+https://github.com/raystyle/agent-primitives.git`,五命令 files/streams/ctxs/ports/pipes)
- config 的 statusline 需 Rust 工具链(`rustup` 装 cargo,Windows/macOS/Linux 三平台),构建由 setup.sh 自动完成;无 Rust 环境可投放预构建 `scripts/bin/harness-call`
- 引擎依赖按域:files/streams 基于 s5,pipes/ports 基于 tailcat,ctxs 基于 ClickHouse chdb llm 库(证书 `CTX_URL/CTX_CERT/CTX_KEY/CTX_CA`,ssh 道兜底);缺位时 structured error 指路
- context 插件两个远程 MCP 的连接变量见 [context README](plugins/context/README.md#客户端配置装插件即接);变量放 `~/.claude/settings.json` 的 `env` 里,不进本仓
- 各语言项目遥测:OTel 标准 SDK(OTLP http/protobuf)推 openobserve,`OTEL_EXPORTER_OTLP_ENDPOINT=$OPENOBSERVE_URL/api/<org>`;ingest 凭据见 [ohmymcp](https://github.com/raystyle/ohmymcp) 仓 `services/openobserve/clients/otlp.env` 模板
- herdr 插件的 herdr-core / herdr-app 两份 SKILL 为官方原文逐字收录,运行时手册以 `hc --skill` / `herdr-app --skill` 为准;`views-dev` 为本仓自写,脚本需 Python ≥3.10
- 客户端:Claude Code(插件市场面)

## 仓库结构

```text
.claude-plugin/marketplace.json   市场清单(六插件)
.github/workflows/build.yml       三平台 CI 矩阵(windows/macos/ubuntu)
Cargo.toml + Cargo.lock           仓根 workspace(monorepo:Rust CLI + 插件市场)
LICENSE                           MIT
plugins/<插件>/README.md          每插件自持文档
plugins/share/skills/             files / streams / pipes / ports
plugins/context/skills/           ctxs + gh-research(gh-mcp 官方原文)
plugins/context/.mcp.json         远程 MCP:gh-mcp(Bearer)
plugins/dev/.mcp.json            远程 MCP:openobserve(OTel)
plugins/herdr/skills/             herdr-core / herdr-app(官方原文)+ views-dev(自写)
plugins/evo/skills/             adr + spec + refine(自进化三步)+ gov(治理驱动)
plugins/dev/skills/           lint + tlm + mcp2cli(运维三件)
plugins/config/runtimes.json      runtime-detect 探测清单(部署位 local 可覆盖)
plugins/config/scripts/           hook.sh(hook 派发薄壳)+ setup(部署器)
crates/harness-call/             harness-call Rust crate(仓级,evo 三模块分库)
```

## 升版纪律

插件 manifest 任何实质变更(hook 名/注册面/描述)必须 bump 版本号再推——Claude Code 同版本号不重拉缓存。LAN 机各自 `claude plugin marketplace update harness-plugins && claude plugin update <插件>@harness-plugins`。

## 许可

[MIT](LICENSE)。skill 均为薄壳:命令说明 + 结果解读 + 示例,真源在 agent-primitives 仓(`--llms` 手册单源)。改命令说明 = 先改 agent-primitives 再同步此仓 skill。
