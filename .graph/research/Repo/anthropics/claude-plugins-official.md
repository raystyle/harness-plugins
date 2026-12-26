---
type: Repo
name: anthropics/claude-plugins-official
role: reference
---

官方插件示例仓。本仓从 0.1.0 重建时的命名与分功能先例。

## 定位

官方插件示例仓(anthropics/claude-plugins-official)。插件体系命名与分功能的官方先例。

## 贡献

①命名模式:全部 kebab-case 短名,无域名前缀——本仓 harness-line/hooks/bus/graph 四名照此;插件名=能力域,不与 skill 名重叠(skill 用动作名,如 bus 插件的 call skill);②分功能:官方按一个插件一个面拆分,不做大杂烩——本仓 statusline+hook 从单插件拆成 line/hooks 两个的判据;③marketplace.json 形:category/description/source 三键最小面。
