# harness-plugins — herdr 生态 harness 插件市场

> 一句话定位:Claude Code 插件市场仓 + Rust CLI 同仓 monorepo,接替 project-evo 的生态位。五插件:share(搬运四域)、context(对话历史 + 远程 MCP 双子 gh-mcp/openobserve)、herdr(官方 SKILL 收录 + views-dev)、config(开发环境面合一:dev-fix hook + statusline + 六 LSP)、dev(evo 八相进化循环)。原语命令 = [raystyle/agent-primitives](https://github.com/raystyle/agent-primitives)(uv 包 `agent-primitives`,五入口 files/streams/ctxs/ports/pipes);GitHub 检索 = [raystyle/gh-mcp](https://github.com/raystyle/gh-mcp)(uv 工具 `gh-mcp`,七只读工具)。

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

开发态(指向工作树,改动即生效,免推送):把 `marketplace add` 的源换成仓根路径,如 `/plugin marketplace add D:/repos/harness-plugins`。

## 插件清单

五插件,能力面(skill / MCP / LSP / hook / 命令工具)分列,明细见各插件 README:

| 插件 | 版本 | 一句话 | 文档 |
|------|------|--------|------|
| [share](plugins/share/README.md) | 0.1.0 | 搬运四域:files / streams / pipes / ports | [README](plugins/share/README.md) |
| [context](plugins/context/README.md) | 0.3.0 | 对话历史 ctxs + 远程 MCP 双子 gh-mcp / openobserve | [README](plugins/context/README.md) |
| [herdr](plugins/herdr/README.md) | 0.2.0 | herdr-core / herdr-app 官方 SKILL 收录 + views-dev | [README](plugins/herdr/README.md) |
| [config](plugins/config/README.md) | 0.3.4 | dev-fix hook + statusline(harness-call)+ runtime-detect + session-archive + 六 LSP + evo 工具 | [README](plugins/config/README.md) |
| [dev](plugins/dev/README.md) | 0.1.0 | evo 八相进化循环 SKILL | [README](plugins/dev/README.md) |

能力面汇总:

- **skill(9)**:share 四域 + ctxs + herdr 双官方 + views-dev + evo
- **MCP(2 远程)**:gh-mcp(Bearer 预共享 token)+ openobserve(OTel 查询),均 ohmymcp fleet 部署
- **LSP(6)**:Python(ty)/ TypeScript / rust-analyzer / gopls / PowerShell / markdown(rumdl)
- **hook(4)**:bash-fix(PreToolUse Windows 编码前缀)、bash-hint(PostToolUseFailure 纠偏)、runtime-detect(SessionStart 环境探测 + 健康告警)、session-archive(SessionEnd 归档)

## 环境前提

- share/context 的命令须在 PATH(安装:`uv tool install git+https://github.com/raystyle/agent-primitives.git`,五命令 files/streams/ctxs/ports/pipes)
- config 的 statusline 需 Rust 工具链(`rustup` 装 cargo,Windows/macOS/Linux 三平台),构建由 setup.sh 自动完成;无 Rust 环境可投放预构建 `scripts/bin/harness-call`
- 引擎依赖按域:files/streams 基于 s5,pipes/ports 基于 tailcat,ctxs 基于 ClickHouse chdb llm 库(证书 `CTX_URL/CTX_CERT/CTX_KEY/CTX_CA`,ssh 道兜底);缺位时 structured error 指路
- context 插件两个远程 MCP 的连接变量见 [context README](plugins/context/README.md#环境变量);变量放 `~/.claude/settings.json` 的 `env` 里,不进本仓
- 各语言项目遥测:OTel 标准 SDK(OTLP http/protobuf)推 openobserve,`OTEL_EXPORTER_OTLP_ENDPOINT=$OPENOBSERVE_URL/api/<org>`;ingest 凭据见 ohmymcp 仓 `services/openobserve/clients/otlp.env` 模板
- herdr 插件的 herdr-core / herdr-app 两份 SKILL 为官方原文逐字收录,运行时手册以 `hc --skill` / `herdr-app --skill` 为准;`views-dev` 为本仓自写,脚本需 Python ≥3.10
- 客户端:Claude Code(插件市场面)

## 仓库结构

```text
.claude-plugin/marketplace.json   市场清单(五插件)
.github/workflows/build.yml       三平台 CI 矩阵(windows/macos/ubuntu)
Cargo.toml + Cargo.lock           仓根 workspace(monorepo:Rust CLI + 插件市场)
LICENSE                           MIT
plugins/<插件>/README.md          每插件自持文档
plugins/share/skills/             files / streams / pipes / ports
plugins/context/skills/           ctxs
plugins/context/.mcp.json         远程 MCP 双子:gh-mcp(Bearer)+ openobserve(OTel)
plugins/herdr/skills/             herdr-core / herdr-app(官方原文)+ views-dev(自写)
plugins/dev/skills/evo/           evo 八相进化循环 SKILL
plugins/config/runtimes.json      runtime-detect 探测清单(部署位 local 可覆盖)
plugins/config/scripts/           hook.sh(hook 派发薄壳)+ setup(部署器)
plugins/config/statusline/        harness-call Rust crate(仓根 workspace 成员)
```

## 升版纪律

插件 manifest 任何实质变更(hook 名/注册面/描述)必须 bump 版本号再推——Claude Code 同版本号不重拉缓存。LAN 机各自 `claude plugin marketplace update harness-plugins && claude plugin update <插件>@harness-plugins`。

## 许可

[MIT](LICENSE)。skill 均为薄壳:动词面 + 判读 + 示例,真源在 agent-primitives 仓(`--llms` 手册单源)。改动词面 = 先改 agent-primitives 再同步此仓 skill。
