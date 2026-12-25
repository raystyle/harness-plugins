# harness-plugins — 状态栏与 Bash hook 双插件

harness-plugins 是一个私有 [Claude Code](https://code.claude/docs/en/plugins) 插件市场仓:两个插件共享一个 Rust 单二进制 harness-call,fail-open。

| 插件 | 能力 |
|------|------|
| harness-statusline | statusline 状态栏(Model/Ctx 色阶条/Time/MCP/LSP/Git/Cron/HOOK 渲染) |
| harness-bash-hooks | Bash hook 面:bash-fix(Windows 盘符路径修复)+ tool-hint 提示三面 |

## 安装

```text
/plugin marketplace add raystyle/harness-plugins
/plugin install harness-statusline@harness-plugins
/plugin install harness-bash-hooks@harness-plugins
```

装后跑一次 setup(构建二进制 + statusline 接线;升版重跑即刷新):

```bash
bash ~/.claude/plugins/cache/harness-plugins/harness-statusline/<版本>/scripts/setup.sh
```

hook 一律 fail-open:内部错误静默放行,绝不挡工具调用。调试:`HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。

## 仓库结构

```text
.claude-plugin/marketplace.json   市场清单(双插件)
.github/workflows/build.yml        CI(三平台编译+测试 / 插件校验+shellcheck)
crates/harness-call/               Rust 单二进制(statusline 渲染 + hook 派发)
plugins/harness-statusline/        状态栏插件(渲染 + setup)
plugins/harness-bash-hooks/        Bash hook 插件(四注册)
```

## 升版纪律

插件 manifest 任何实质变更(hook/注册面/描述)必须 bump 版本号再推——Claude Code 同版本号不重拉缓存。

## 许可

[MIT](LICENSE)。
