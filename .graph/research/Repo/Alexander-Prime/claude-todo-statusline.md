---
type: Repo
name: Alexander-Prime/claude-todo-statusline
role: reference
stars: 0
---

GitHub 全域唯一做 todos 状态栏的项目(2026-12 检索)。零星但思路完整。

## 定位

GitHub 全域唯一 todos 状态栏项目(gh search "claude todo statusline" 仅此一家)。零星小项目但架构完整:/todo skill 维护 ~/.claude/todos/<session_id>.md 会话 checklist + UserPromptSubmit hook 按文件 mtime 防抖保活 + statusline.sh 渲染。

## 贡献

渲染形:☑ done/total ▰▰▱ 进度条 + 前 3 条未完项(亮/常/暗三级渐变)+ OSC8 超链接指回清单文件(iTerm2/Kitty/WezTerm 可点击)。两个细节:①空清单时输出 \033[1A 光标上移转义收掉整行(未文档行为,作者自己标注 "if it breaks, print a placeholder");②SessionStart hook 清理 30 天未动文件。

## 裁定

否决其自建 md 路线——CC 已有原生任务落盘(~/.claude/tasks/<sid>/*.json),自建文件 = 双源真相 + 额外 hook 维护;采纳其进度条 + 首条未完项的显示形。
