# harness-plugins — statusline + hook 基建插件

harness-plugins 是一个私有 [Claude Code](https://code.claude/docs/en/plugins) 插件市场仓:单插件 **config**——Rust 单二进制 harness-call 承载的 statusline 状态栏 + hook 基建,fail-open。

| 插件 | 能力 |
|------|------|
| config | statusline 状态栏 + hook 基建(bash-fix 路径修复 / tool-hint 提示三面) |

## 安装

```text
/plugin marketplace add raystyle/harness-plugins
/plugin install config@harness-plugins
```

装后跑一次 setup(构建二进制 + statusline 接线;升版重跑即刷新):

```bash
bash ~/.claude/plugins/cache/harness-plugins/config/<版本>/scripts/setup.sh
```

## hook 面

| hook | 事件 | 作用 |
|---|---|---|
| bash-fix | PreToolUse(Bash) | Windows 盘符反斜杠路径改写正斜杠 |
| tool-hint-post | PostToolUse(Bash) | powershell → pwsh;裸 python/pip → uv 指路 |
| tool-hint-fail | PostToolUseFailure(Bash) | 路径修复提示 + uv 指路 |
| tool-hint-edit | PostToolUse(Edit/Write) | 注释纪律轻提示 |

hook 一律 fail-open:内部错误静默放行,绝不挡工具调用。调试:`HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。

## 仓库结构

```text
.claude-plugin/marketplace.json   市场清单(单插件)
.github/workflows/build.yml        CI(三平台编译+测试 / 插件校验)
crates/harness-call/               Rust 单二进制(statusline 渲染 + hook 派发)
plugins/config/                    插件本体(hook 注册 + setup 脚本)
```

## 升版纪律

插件 manifest 任何实质变更(hook/注册面/描述)必须 bump 版本号再推——Claude Code 同版本号不重拉缓存。

## 许可

[MIT](LICENSE)。
