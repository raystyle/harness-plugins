# harness-bash — bash 域 hook 宿主与 hook 规范

bash 域 hook 挂点注册 + bash-fix 规则宿主;**hook 规范正文在此**——其他插件经规则文件生效各自 hook 规则。

## hook 规范(跨插件)

**注册集中,规则分散**:PreToolUse(Bash) 挂点只由本插件注册一次;任何插件的规则都经自己的 `rules/tool-hint-pre.json` 生效。

### 四个基础 hook 挂点

| 挂点 | 事件 | 注册者 |
|-----|------|------|
| tool-hint-pre | PreToolUse(Bash) | 本插件(harness-bash) |
| tool-hint-post | PostToolUse(Bash) | harness-hooks |
| tool-hint-fail | PostToolUseFailure(Bash) | harness-hooks |
| tool-hint-edit | PostToolUse(Edit/Write) | harness-hooks |

### 规则文件形(`rules/tool-hint-pre.json`)

```json
{"rules": [{"name": "规则名(全局唯一)", "kind": "deny|rewrite", "when": {...}, "message": "deny 文案", "action": "rewrite 动作名"}]}
```

- 条件面:`tool` / `command_has_word`(整词匹配)/ `command_contains` / `not_contains` / `flag_num_ge{flag,min}`(旗标数值阈值)/ `platform`(windows)
- `kind: deny` → PreToolUse deny + message;`kind: rewrite` → updatedInput(内置动作名,如 `win_paths_to_forward_slash`,不做字符串模板 DSL);`kind: hint` → 放行 + additionalContext 软提示(不 deny 不改写,指路 skill 纪律);`once: true`(hint 专用)→ 每会话只提示一次,状态落 `<项目根>/.claude/state/hint-<规则名>-<session_id>`

### 规则发现面与优先级

1. 调用方插件(`$CLAUDE_PLUGIN_ROOT/rules/`)——hook 从哪个插件注册,谁的规则先载
2. 全部已启用插件的 `installPath/rules/tool-hint-pre.json`(installed_plugins.json 扫描)
3. 编译内嵌默认兜底(规则文件全丢不裸奔)

**同名规则首见优先**(先发现者胜,后到跳过);deny 规则全部评估,任一命中即 deny。

### 新插件接入

插件目录放 `rules/tool-hint-pre.json` 即可,无需注册任何 hook——harness-bash 的 pre 挂点会自动发现并执行。例:harness-hooks 放 iii-guard 两规则,harness-bash 放 bash-fix 规则,同一挂点合并生效。

## 退出纪律(fail-open)

内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用。

## 二进制依赖

hook.sh 解析序:预部署稳定位 `~/.config/harness-plugins/bin/harness-call`(harness-line 的 setup 部署)→ 仓内 target → 缺失静默放行。

调试:`HC_DEBUG=1`(hook 派发落 `<项目根>/.claude/state/hook-debug.log`)。
