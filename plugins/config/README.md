# config — 开发环境面合一插件

dev-fix hook(Windows 修复)+ statusline(状态栏六行 + HOOK 运行态,三平台)+ runtime-detect(SessionStart 环境探测)+ session-archive(会话归档)+ 六 LSP + evo 工具子命令(流程 SKILL 在 dev 插件)。核心是一个 Rust 单二进制 **harness-call**。

## 快速开始

装好 `config@harness-plugins` 后手动跑一次 setup(或在仓根 `CLAUDE_PLUGIN_ROOT` 指插件目录跑):

```bash
bash ~/.claude/plugins/cache/harness-plugins/config/<最新版本>/scripts/setup.sh
```

setup 做四件事:cargo 构建(无 Rust 时可用预投放二进制 `scripts/bin/harness-call`)→ 二进制落 `~/.config/harness-plugins/bin/harness-call`(统一无后缀名,三平台一致)→ 部署稳定渲染入口 `harness-call-render.sh` 并把 `statusLine.command` 指向它 → 项目级记忆归档接线与 `.gitignore` 会话实体条目。入口与二进制均不含版本号,**升版免改 settings**,升版后重跑 setup 即刷新。

## harness-call 单二进制

crate 在仓级 `crates/harness-call/`(0.3.10 起迁出 plugins/config/statusline——工具源码不归档在状态栏目录),仓根 Cargo workspace 成员(0.3.0 起,bash/jq/node 管线退役)。spawn 治理:stdin JSON 一次解析;MCP/LSP 自足重算单进程内;git 状态 5s / tag 1h TTL 缓存;MCP/LSP 60s 缓存。

### statusline 渲染面

六行 = 模型/Context/Time │ MCP │ LSP │ Git(含 `Tag: vX.Y.Z+N` tag 落后计数)│ Cron │ HOOK。

HOOK 行合并态:静态三源清单(全局/项目级 settings + 已启用插件 manifest)为底,本会话跑过的叠 `✓/✗ 名 耗时`(绿/红),未触发的 `◌ 名` 灰显——全貌恒在。

三平台(Windows/macOS/Linux)由 CI 矩阵把门(`.github/workflows/build.yml`)。无 Rust 的机器走**预投放二进制**:仓内 `bash plugins/config/scripts/drop-binary.sh` 投本平台产物到 `scripts/bin/<triple>/`(随插件包分发,插件缓存无源码时 setup 直接用);多平台产物 = CI artifact 按 triple 名拷入同目录。setup 解析序:cargo 构建(有源码有 cargo)→ `<triple>/` 预投放 → 旧平铺形(兼容)。

### hook 派发

plugin.json 四注册(SessionStart / PreToolUse / PostToolUseFailure / SessionEnd)统一指 `hook.sh <name>` 薄壳,实现在 harness-call 单二进制内。hook.sh 解析序:预部署稳定位 → 仓内 target(开发态)→ 二进制缺失时静默放行(首装窗口零伤害)。

| hook | 事件 | 行为 | 平台 |
|-----|------|------|------|
| bash-fix | PreToolUse(Bash) | chcp/UTF-8 环境前缀 + MSYS 路径保护 + venv 条件激活 | Windows(`cfg!(windows)` 守卫,他台零开销放行) |
| md-guard | PreToolUse(Edit\|Write\|MultiEdit) | 项目稳定约束编辑时点门:.md 目标不在各仓 `.claude/evo.json` `md_governance.allow` 白名单 → deny(与 lint relations 同源同数据;无声明仓 no-op;fail-open 只护内部错,白名单未命中 = deny 本职;路径归一判例:反斜杠→正斜杠再剥仓相对) | 三平台 |
| flow-guard | PreToolUse(Edit\|Write\|MultiEdit) | 流程期文件边界门:flow 运行中,待完成节点 write glob 之外的文件改动 → deny(节点声明:对象形 `{"deps":[],"write":["glob"]}`;全项目级流程 write=`**`;无流程/数组形节点放行) | 三平台 |
| comment-hint | PostToolUse(Edit\|Write\|MultiEdit) | 注释纪律轻提示:代码注释含日期戳/迁移叙事/退役注记等历史轨迹 → 提示重写为当前 WHY(历史归 git 提交信息不归注释);非代码文件不触发 | 三平台 |
| tool-hint-fail | PostToolUseFailure(Bash\|WebFetch\|WebSearch) | Bash:反斜杠路径/PowerShell 语法/pwsh 优先/python·pip 失败且无 uv → 提示 uv-tool skill;WebFetch/WebSearch 失败 → 提示改走 search-fetch skill(servo-fetch 本地引擎,绕 claude.ai 域名安检) | 同上 |
| tool-hint-post | PostToolUse(Bash) | 成功也轻提示:powershell(5.1)→ pwsh 优先;python/pip 系命令且无 uv → uv-tool skill(三平台) | 同上 |
| runtime-detect | SessionStart(startup) | 探测 PATH 编程环境 additionalContext 注入(agent 开工即知本机有什么);探测清单外置 runtimes.json,版本 6h 缓存;原语命令装了但引擎缺位时健康告警;环境快照面:目录型变量(CARGO_HOME/RUSTUP_HOME/GOPATH 等)指向已删目录时点名(壳孵自退役前环境,注册值已新重启即愈) | 三平台 |
| session-archive | SessionEnd | transcript 增量镜像到 `<项目>/.claude/sessions/` + INDEX.md(字节游标 + 前缀校验);`HC_SESSION_ARCHIVE=0` 可关 | 三平台 |

退出纪律(fail-open,吸收自 [itsthecsguy/ratchet](https://github.com/itsthecsguy/ratchet) 的 exit discipline):内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用。每次运行落会话 jsonl(`<项目根>/.claude/state/`,0.3.24 起操作数据项目自持(0.3.26:bash-hint pwsh 优先 + herdr 两件进 setup 附属检测与 runtimes 清单);项目根定位失败 = 原子暴露:stderr 一行 + 零写入,绝不落全局),即状态栏 HOOK 行的数据源。

### evo 工具子命令

命令摊平形(0.3.14 起,无大命令前缀),三平台:

- `harness-call trace <session.jsonl> [--limit N]`:意图轨迹(CSI/OSC 剥离,四组数 + 每文件意图时间线)——evo 循环第 2 步自省的数据面
- `harness-call graph [health|deps <路径>]`:事实源→派生物边表(项目自持 `.claude/evo.json`,进 git),STALE=0 才许验收——四相图依赖咬合的把门器
- `harness-call lint`:六面把门——skills 头 / sessions 对账 / memory 指针 / evo 配置 / **relations**(声明式跨文件一致性:插件版本对齐、文档记载、目录完整、md 链接、agent 上下文健康、MCP 归属、术语文风)/ **alint 外部门**(`.alint.yml` 规则集,warning+ 计红;binary 缺位警不阻门)
- `harness-call flow <start|next|done|fail|status>`:DAG 任务流程控制——模板在项目 `.claude/evo.json` flows.*(adr/spec/refine/gov/ship 六流),状态落 `.claude/flows.db`;deps 未齐 `done` 被拒(loop 型 skill 防乱序/跳步)
- `harness-call release <plugin> <ver> [note]`:版本 bump 三面同步(plugin.json 唯一版本源 / README 表 / CHANGELOG)

### 遥测(OTLP)

手写 OTLP(零 OTel SDK,短命 CLI 一条一发),openobserve 收。开关 `HC_TELEMETRY`(off/开,缺省开);端点三级解析:`HC_OTEL_ENDPOINT` > `OTEL_EXPORTER_OTLP_ENDPOINT` > 缺省 `http://lan-linux:5080/api/harness_call`(独立 org,零 env 注入需求);认证 `OTEL_EXPORTER_OTLP_HEADERS`(Basic b64)。hook span 带 `ok` / `err` / `ms` 属性——错误分析:openobserve 按 `service_name = 'harness-call' AND ok = '0'` 过滤(注意流名 `default`,µs 时间窗)。statusline.render 每会话 10 分钟一发(降采样防淹)。

## LSP(六)

键名保持 server 命令名,状态栏显示语言名(pwsh/golang/markdown/rust/python/typescript)。

| server 键 | 状态栏显示 | 形态 |
|------|--------|------|
| typescript-language-server | typescript | `--stdio`,等同 anthropics/claude-plugins-official 挂载 |
| ty | python | `server` 子命令 |
| rust-analyzer | rust | 官方形 |
| gopls | golang | 官方形 |
| PSES | pwsh | `pwsh -File Start-EditorServices.ps1` 启动;`PSES_HOME` 定位装位 |
| rumdl | markdown | `server` 子命令,stdio |

## 故障排查

- **状态栏不显示 / HOOK 行全灰**:setup 未跑或二进制缺失,重跑 setup
- **会话不归档**:确认插件版本 ≥0.3.4(SessionEnd 由 plugin.json 注册);`HC_SESSION_ARCHIVE=0` 为显式关闭
- **runtime-detect 版本过期**:6h 缓存,删 `<项目根>/.claude/state/version-<cmd>.json` 强制重探
- **状态栏 HOOK 行 ✗(如 runtime-detect 5s)**:功能大概率已成功(上下文已注入),✗ 只表示耗时破 5s 记账线——典型为 29 个版本缓存同时过期的冷启动(每 spawn 100-250ms);预热即消:手动跑一轮各命令 `--version` 后缓存再续 6h
