# harness-statusline — 状态栏

statusline 状态栏渲染器,Rust 单二进制 **harness-call**(与 [harness-bash-hooks](../harness-bash-hooks/README.md) 共享同一二进制)。

## 渲染面

- L1 `Model │ Ctx(色阶进度条 used/total pct%)│ Time`
- L2 `MCP:` / L3 `LSP:`(载荷有即显)
- L4 `Branch │ Tag(+N 落后计数)│ Staged/Modified/Untracked │ Dir`
- L5 `Cron`(项目 .claude/scheduled_tasks.json)
- L6 `HOOK:`(静态注册面三源:全局/项目 settings + 已启用插件 manifest)

## 快速开始

```bash
bash plugins/harness-statusline/scripts/setup.sh
```

setup 做:cargo 构建 → 二进制落 `~/.config/harness-plugins/bin/harness-call` → statusLine 接线(升版免改 settings,重跑 setup 即刷新)。

## 故障排查

- **状态栏不显示**:setup 未跑或二进制缺失,重跑 setup
