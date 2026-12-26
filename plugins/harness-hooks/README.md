# harness-hooks — hook 面

四个基础 hook(实现由 Rust 单二进制 harness-call 派发,fail-open):

| 基础 hook | 事件 | 行为 |
|-----|------|------|
| tool-hint-pre | PreToolUse(Bash) | 规则集门:`rules/tool-hint-pre.json` 驱动(iii-guard 两 deny 规则 + bash-fix 路径改写)——iii-guard/bash-fix 是规则不是 hook |
| tool-hint-post | PostToolUse(Bash) | powershell → pwsh 优先;裸 python/pip → uv 指路 |
| tool-hint-fail | PostToolUseFailure(Bash) | 反斜杠路径修复提示 + uv 指路 |
| tool-hint-edit | PostToolUse(Edit/Write) | 注释纪律轻提示(历史轨迹噪声 → 重写为当前 WHY) |

退出纪律(fail-open):内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用。

## 规则文件(tool-hint-pre)

`rules/tool-hint-pre.json` 是 tool-hint-pre 的规则集,形:

```json
{"rules": [{"name": "...", "kind": "deny|rewrite", "when": {...条件...}, "message": "deny 文案", "action": "rewrite 动作名"}]}
```

- 查找序:`$CLAUDE_PLUGIN_ROOT/rules/` → 编译内嵌默认(规则文件丢失不裸奔)
- `kind: deny` 出 PreToolUse deny;`kind: rewrite` 走内置动作(`win_paths_to_forward_slash`)
- 条件面:`tool` / `command_has_word` / `command_contains` / `not_contains` / `flag_num_ge{flag,min}` / `platform`

## 二进制依赖

hook.sh 解析序:预部署稳定位 `~/.config/harness-plugins/bin/harness-call`([harness-line](../harness-line/README.md) 的 setup 部署)→ 仓内 target(开发态)→ 缺失静默放行。只装本插件时跑一次本目录 `setup.sh`(转发 harness-line 的部署器)。

调试:`HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。
