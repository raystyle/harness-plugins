# config — statusline + hook 基建插件

statusline 状态栏 + hook 基建(bash-fix 路径修复/tool-hint 提示三面)。核心是一个 Rust 单二进制 **harness-call**,hook 一律 fail-open。

## 快速开始

```bash
bash plugins/config/scripts/setup.sh
```

setup 做:cargo 构建 → 二进制落 `~/.config/harness-plugins/bin/harness-call` → statusLine 接线(升版免改 settings,重跑 setup 即刷新)。

## harness-call

crate 在仓级 `crates/harness-call/`。定位:**只为 Claude Code 状态栏与 hook 服务**——无遥测、无远程面;调试走 `HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。

### statusline 渲染面

- L1 `Model │ Ctx(色阶进度条 used/total pct%)│ Time`
- L2 `MCP:` / L3 `LSP:`(载荷有即显)
- L4 `Branch │ Tag(+N 落后计数)│ Staged/Modified/Untracked │ Dir`
- L5 `Cron`(项目 .claude/scheduled_tasks.json)
- L6 `HOOK:`(静态注册面三源:全局/项目 settings + 已启用插件 manifest)

### hook 面

| hook | 事件 | 行为 |
|-----|------|------|
| bash-fix | PreToolUse(Bash) | Windows:盘符反斜杠路径(X:\)改写正斜杠(PreToolUse updatedInput);他台零开销放行 |
| tool-hint-post | PostToolUse(Bash) | powershell → pwsh 优先;裸 python/pip → uv 指路 |
| tool-hint-fail | PostToolUseFailure(Bash) | 反斜杠路径修复提示 + uv 指路 |
| tool-hint-edit | PostToolUse(Edit/Write) | 注释纪律轻提示(历史轨迹噪声 → 重写为当前 WHY) |

退出纪律(fail-open):内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用。

## 故障排查

- **状态栏不显示**:setup 未跑或二进制缺失,重跑 setup
- **HC_DEBUG=1 看派发**:每次 hook 落一行到 `<项目根>/.claude/state/hook-debug.log`
