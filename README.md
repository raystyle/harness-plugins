# harness-plugins — 状态栏 · hook · iii 总线 · bash · 研究库 · 任务流程

harness-plugins 是一个私有 [Claude Code](https://code.claude/docs/en/plugins) 插件市场仓:六个插件,各管一个域。

| 插件 | 域 | 能力 |
|------|----|------|
| harness-line | 状态栏 | statusline 渲染(Model/Ctx 色阶条/Time/Git 含 Push/Pull/MCP/Goal/Cron/SKILL/HOOK) |
| harness-hooks | hook 三面 | tool-hint-post/fail/edit 注册(命令后提示/失败修复/注释纪律) |
| harness-bash | bash 域 | tool-hint-pre 挂点(规则集门:bash-fix 路径改写 + once/hint 规则)+ bash skill(命令分类纪律)+ hook 规范正文 |
| harness-bus | iii 总线 | call skill(连接铁律/-n ccoe/call 五硬规则/observe/函数速查) |
| harness-research | 研究库 | harness-research MCP 挂 `.research/`(markdown 图存储,Requirement 为根)+ research skill(调研流程 + 库 Cypher 操作) |
| harness-flow | 任务流程 | harness-flow MCP 挂 `.flow/`(单次开发任务图,用完可清)+ flow skill(Task 工具 × 有向有环图:NEXT 计划序 + BACK 执行后回连) |

## 安装

```text
/plugin marketplace add raystyle/harness-plugins
/plugin install harness-line@harness-plugins
/plugin install harness-hooks@harness-plugins
/plugin install harness-bash@harness-plugins
/plugin install harness-bus@harness-plugins
/plugin install harness-research@harness-plugins
/plugin install harness-flow@harness-plugins
```

装后跑一次 setup(构建二进制 + statusline 接线;升版重跑即刷新):

```bash
bash ~/.claude/plugins/cache/harness-plugins/harness-line/<版本>/scripts/setup.sh
```

hook 一律 fail-open:内部错误静默放行,绝不挡工具调用。调试:`HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。

## hook 规范

四个基础挂点(tool-hint-pre/post/fail/edit);注册集中、规则分散——任何插件在 `rules/tool-hint-pre.json` 放规则即生效(发现面:调用方插件 → 全部已装插件 → 内嵌兜底;同名首见优先)。规范正文在 [harness-bash](plugins/harness-bash/README.md)。

## 仓库结构

```text
.claude-plugin/marketplace.json   市场清单(六插件)
.github/workflows/build.yml        CI(三平台编译+测试 / 插件校验+shellcheck)
crates/harness-call/               Rust 单二进制(statusline 渲染 + hook 派发)
plugins/harness-line/              状态栏插件(渲染 + setup)
plugins/harness-hooks/             hook 三面插件(post/fail/edit 注册)
plugins/harness-bash/              bash 域插件(pre 挂点 + 规则 + bash skill)
plugins/harness-bus/               iii 总线调用插件(call skill)
plugins/harness-research/          研究库插件(harness-research MCP + research skill)
plugins/harness-flow/              任务流程插件(harness-flow MCP + flow skill)
```

## 升版纪律

插件 manifest 任何实质变更(hook/注册面/描述)必须 bump 版本号再推——Claude Code 同版本号不重拉缓存。

## 许可

[MIT](LICENSE)。
