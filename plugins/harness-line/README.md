# harness-line — 状态栏

statusline 状态栏渲染器,Rust 单二进制 **harness-call**(与 [harness-hooks](../harness-hooks/README.md) 共享同一二进制)。

## 渲染面

- L1 `Model │ Ctx(色阶进度条 used/total pct%)│ Time`
- L2 `Branch │ Push ↑N/Pull ↓N(远端差集)│ Tag(+N 落后计数)│ Staged/Modified/Untracked │ Dir`
- L3 `MCP:`(三源推导)│ LSP(载荷有即显)
- L4 `Goal:`(会话任务面 ☑ done/total ❯ 首个未完成任务,读 ~/.claude/tasks/<session_id>/ 落盘)
- L5 `Cron:`(durable 任务 .claude/scheduled_tasks.json + loop 模式 .claude/loop.md 探测)
- L6 `HOOK:`(静态注册面三源:全局/项目 settings + 已启用插件 manifest)
- L7 `SKILL:`(本会话用过的 skill,时序去重)

(条件行缺数据即整行不显示,行号随之收紧)

## 快速开始

```bash
bash plugins/harness-line/scripts/setup.sh
```

setup 做:cargo 构建 → 二进制落 `~/.config/harness-plugins/bin/harness-call` → statusLine 接线(升版免改 settings,重跑 setup 即刷新)。

## 故障排查

- **状态栏不显示**:setup 未跑或二进制缺失,重跑 setup
