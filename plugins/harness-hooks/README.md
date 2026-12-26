# harness-hooks — hook 面:tool-hint 三面

注册 PostToolUse/PostToolUseFailure 挂点(tool-hint 三面);PreToolUse 挂点由 [harness-bash](../harness-bash/README.md) 注册。

| 基础 hook | 事件 | 行为 |
|-----|------|------|
| tool-hint-post | PostToolUse(Bash) | powershell → pwsh 优先;裸 python/pip → uv 指路 |
| tool-hint-fail | PostToolUseFailure(Bash) | 反斜杠路径修复提示 + uv 指路 |
| tool-hint-edit | PostToolUse(Edit/Write) | 注释纪律轻提示(历史轨迹噪声 → 重写为当前 WHY) |

退出纪律(fail-open):内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用。

hook 规范正文(四挂点/规则文件形/发现面/优先级)见 [harness-bash README](../harness-bash/README.md)。

## 二进制依赖

hook.sh 解析序:预部署稳定位 `~/.config/harness-plugins/bin/harness-call`(harness-line 的 setup 部署)→ 仓内 target → 缺失静默放行。只装本插件时跑一次本目录 `setup.sh`(转发 harness-line 的部署器)。

调试:`HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。
