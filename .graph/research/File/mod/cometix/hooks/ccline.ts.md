---
type: File
name: mod/cometix/hooks/ccline.ts
---

CCometixLine 的 companion 桥实现。数据面备选架构。

## 机制

CC 内 hook 事件 → 写 bridge/<session>.json 文件 → 外部 TUI 进程读文件画 UI。只做数据桥不画 UI。

## 角色

SKILL 行需求中的备选架构:当时对照两路线(companion 桥 vs 转录直读),选转录直读(零新组件:载荷自带 transcript_path,扫 JSONL 里 name=="Skill" 的 tool_use 即可)。桥路线适合载荷拿不到的持续态数据。
