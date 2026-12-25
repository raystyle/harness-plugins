# harness-bash-hooks — Bash hook 面

Bash 域的四个 hook(实现由 Rust 单二进制 harness-call 派发,fail-open):

| hook | 事件 | 行为 |
|-----|------|------|
| bash-fix | PreToolUse(Bash) | Windows:盘符反斜杠路径(X:\)改写正斜杠(PreToolUse updatedInput);他台零开销放行 |
| tool-hint-post | PostToolUse(Bash) | powershell → pwsh 优先;裸 python/pip → uv 指路 |
| tool-hint-fail | PostToolUseFailure(Bash) | 反斜杠路径修复提示 + uv 指路 |
| tool-hint-edit | PostToolUse(Edit/Write) | 注释纪律轻提示(历史轨迹噪声 → 重写为当前 WHY) |

退出纪律(fail-open):内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用。

## 二进制依赖

hook.sh 解析序:预部署稳定位 `~/.config/harness-plugins/bin/harness-call`([harness-statusline](../harness-statusline/README.md) 的 setup 部署)→ 仓内 target(开发态)→ 缺失静默放行。只装本插件时跑一次本目录 `setup.sh`(转发 harness-statusline 的部署器)。

调试:`HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。
