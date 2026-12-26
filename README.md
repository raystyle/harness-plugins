# ray 的私有 Claude Code 插件

四个插件,各管一个安装选择单元:核心件(statusline+hook+bash 纪律)、iii 总线、研究文档库、开发任务流程。

| 插件 | 域 | 能力 |
|------|----|------|
| harness-core | 会话基建 | statusline 渲染 + 四挂点 hook(规则集门)+ bash skill(命令纪律);Rust 单二进制 harness-call |
| harness-bus | iii 总线 | call skill(连接铁律/-n ccoe/call 五硬规则/observe/函数速查) |
| harness-graph | 图数据两库 | research MCP 挂 `.research/`(先例调研沉淀,Requirement 为根)+ flow MCP 挂 `.flow/`(单次开发任务图,用完可清);双 skill:research + flow |

## 安装

```text
/plugin marketplace add raystyle/harness-plugins
/plugin install harness-core@harness-plugins
/plugin install harness-bus@harness-plugins
/plugin install harness-graph@harness-plugins
```

装后跑一次 setup(构建二进制 + statusline 接线;升版重跑即刷新):

```bash
bash ~/.claude/plugins/cache/harness-plugins/harness-core/<版本>/scripts/setup.sh
```

hook 一律 fail-open:内部错误静默放行,绝不挡工具调用。调试:`HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。

## hook 规范

四个基础挂点(tool-hint-pre/post/fail/edit);注册集中、规则分散——任何插件在 `rules/tool-hint-pre.json` 放规则即生效(发现面:调用方插件 → 全部已装插件 → 内嵌兜底;同名首见优先)。规范正文在 [harness-core](plugins/harness-core/README.md)。

## 仓库结构

```text
.claude-plugin/marketplace.json   市场清单(三插件)
.github/workflows/build.yml        CI(三平台编译+测试 / 插件校验+shellcheck)
crates/harness-call/               Rust 单二进制(statusline 渲染 + hook 派发)
plugins/harness-core/                会话基建插件(statusline + hook + bash skill + setup)
plugins/harness-bus/               iii 总线调用插件(call skill)
plugins/harness-graph/              图数据插件(research + flow 双 MCP,双 skill)
```

## 升版纪律

插件 manifest 任何实质变更(hook/注册面/描述)必须 bump 版本号再推——Claude Code 同版本号不重拉缓存。

## 许可

[MIT](LICENSE)。
