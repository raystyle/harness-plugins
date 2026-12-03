---
name: herdr-ops
description: Herdr window primitives and their exact commands — space(工作台)、tab(分页窗口)、pane(主窗格/分屏窗格)、peek 子窗口浮层、窗口树(sub_agents)。Covers how to create each form, the layout hierarchy, tree-forming conditions (--parent rules, local vs remote), and the peek float. Use when the user says 开空间/开工作台、开子窗口、分屏、开 tab、弹浮层、窗口树、树状工作台、agents 列表树, or asks to embed a remote workbench or spawn a child window under the main window. Do not use for writing views mods (herdr-dev) or reading the full official manuals (herdr-core/herdr-app verbatim skills).
---

# window-ops — 窗口原语:命令与布局

六原语 + 布局层级 + 窗口树的形成条件(2026-12-03 实测;官方手册为准:`herdr-app --skill` / `hc --skill`)。

## 原语对照表(术语 → 命令)

| 原语 | 官方概念 | 创建命令 | 布局语义 |
|---|---|---|---|
| 空间(工作台) | space | `herdr-app do space.new --name X [--machine M] --folder D` | 侧栏一级;绑机器+目录;远程空间整树落远端 |
| 分页窗格(tab 窗口) | tab | `herdr-app do tab.new --name X [--argv '["claude"]'] --folder D` | space 内分页,顶栏切换,整面替换 |
| 主窗格(主窗口) | tab 的首 pane | tab.new 自带;`agent.focus --terminal <t>` 聚焦 | 当前 tab 的主显示位 |
| 分屏窗格(分屏窗口) | pane | `herdr-app do pane.split --direction right --argv '[…]'` | 同 tab 内左右/上下分格;`pane.close --pane P` 关 |
| 子窗口(浮层) | overlay(peek) | `herdr-app do terminal.peek --terminal <t>` | 浮在当前 tab 上:✕ 收回 / ↗ 升格 tab / 可拖动 |
| 窗口树 | sub_agents | 见下"窗口树的形成条件" | 左栏 agents 列表的 └├ 嵌套 |

## 布局层级

```text
space(空间)── 绑机器(machine)与 folder
  └─ tab(分页)──── 顶栏切换
      └─ pane(窗格)── 主窗格 + 分屏窗格
          └─ terminal(台,herdr-core 管)── 生命面与显示面分离
浮层(peek)── 不占 tab/pane,叠在当前视图上
```

## 窗口树的形成条件

树行 = `herdr-app ls` 里 pane 台的 `sub_agents` 字段;渲染条件(agents mod 源码级):

1. **父台必须在窗格模型里**(tab.new / pane.split 起的台,有 pane)
2. **子台 parent 链通到父台**,且子台 live
3. 浮层(peek)**不进窗格模型**——被 peek 的台本身无树行,但树中的台可 peek

建立父子关系的命令:

```bash
# 本机:--parent 指向窗格里的台(实测:t6f → main-kid 形成窗口树)
hc run --bg --name <子名> --parent <窗格台址> claude

# 远程台挂树:--parent 用远程局部址(同 core 校验);本地台地址跨机校验 not_found
hc run --on <machine> --bg --name <子名> --parent <远程局部址> claude
```

**不带 --parent 的坑**:parent = 调用 shell 的瞬时宿主(bash 一条命令一个进程),命令一结束链断,树不成——从 agent 的 Bash 工具 spawn 必须显式 --parent。

## 常用组合(实测配方)

```bash
# 本窗口起子窗口(浮层):起台 → peek
hc run --bg --name sub claude
herdr-app do terminal.peek --terminal <返回地址>

# 主窗口树 + 浮层:--parent 建父子关系 → peek 显示子台
hc run --bg --name main-kid --parent t<主窗格台> claude
herdr-app do terminal.peek --terminal <子台>

# 远程工作台嵌入本空间:远程起台 → 本机 tab 挂 attach 桥
hc run --on <machine> --bg --name cc --cwd <远程目录> claude
herdr-app do tab.new --name "<machine>" --argv '["hc","attach","<machine>/<台址>"]'

# 专用远程空间(整树落远端,新 tab 自动跟机器)
herdr-app do space.new --name "<machine>" --machine <machine> --folder <远程目录>
herdr-app do space.select --id <space 全址>   # 切过去后 tab.new 落远端
```

## 边界

- tab.new 无 `--machine` 参数:落点跟**当前聚焦 space** 的机器——本机聚焦时起的 tab 是本机的
- 跨机器 peek 后 keep-as-tab 有边角(上游 issue):浮层 ✕/↗ 可靠,keep 观版本
- 树是窗格面资产:浮层/纯后台台无树行;要树,父台先进窗格(tab 或 pane)
