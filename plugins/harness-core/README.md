# harness-core — harness 核心件

statusline + 四挂点 hook + bash skill,一套 Claude Code 会话基础设施。Rust 单二进制 **harness-call**(statusline 渲染 + hook 派发,fail-open)。

## 三面

| 面 | 内容 |
|---|---|
| statusline | Model/Ctx 色阶条/Time/Git(Branch+Push/Pull+Tag+计数)/MCP/Goal(会话任务 ☑)/Cron+Loop/SKILL/HOOK 渲染 |
| hook | 四挂点:tool-hint-pre(规则集门:iii-guard 式 deny/hint/once + bash-fix 路径改写)/post(命令后提示)/fail(失败修复提示)/edit(注释纪律) |
| skill(bash) | CC 内 bash 命令纪律:阻塞/非阻塞分类(≥10s 一律 run_in_background)、有状态失败处理、Monitor watch 三分形态 |

## 安装与部署

```bash
bash plugins/harness-core/scripts/setup.sh
```

setup 构建/定位二进制到 `~/.config/harness-plugins/bin/harness-call`,statusLine 接线(升版重跑即刷新)。hook 由 plugin.json 注册,装完即生效。

## hook 规范

注册集中、规则分散——任何插件在 `rules/tool-hint-pre.json` 放规则即生效(harness-bash 时代的规范,发现面:调用方插件 → 全部已装插件 → 内嵌兜底;同名首见优先)。规则形:`{name, kind: deny|rewrite|hint, once?, when{条件面}, message, action}`。

## 退出纪律(fail-open)

内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用。调试:`HC_DEBUG=1`(落 `<项目根>/.claude/state/hook-debug.log`)。
