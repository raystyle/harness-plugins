---
name: streams
description: Post and replay incremental messages in persistent streams. Lists rooms, reads a stream with live follow, posts to a room, sends a DM, appends a line, or posts a receipt and notifies the recipient in one step. Use when the user says 回执、广播、私信、留痕、读流、房间清单、post a receipt、broadcast、dm、replay a stream. Do not use for file payloads (use files), live bytes (use pipes), or the retired rooms/tasks subcommands (bare ls is the list).
---

# streams — 跨机留痕消息(频道与私信)

给其他 agent 发需要留痕的消息:回执、广播、私信,或回放读历史流。消息按 append-only 流存储,发出去就不撤回,更正靠追加新行。

## 命令

```bash
streams ls                       # 房间清单(fleet 为回执主频道)
streams ls [流名] [--from <seq>|--resume] [-n N] [-f]
                                 # 读流;-f 活跟随(Ctrl+C 退 130);
                                 # 默认尾读 100 行,全量 --from 0;
                                 # cursor 机内不共享,换机从 0 起
streams room <房名>              # 读房(-f 活跟随)
streams room <房名> <消息>       # 说房
streams room <房名> <消息> --file <文件> [--lines N:M]   # 带日志切片
streams dm <对方别名> <消息>     # 私信(流名按双别名排序自动定,避免双开劈叉)
streams append <流> <一行>       # 追加可回放行;stdin 形:cat x | streams append <流>
streams send <id> <流> <消息> [--force]
                                 # 先入流再叫人(留痕 + 知会一道;--force 跳门控)
```

## 使用约定(IM 映射)

- 一行一事,带端名前缀(勿手写裸追加;append 自动加 `<host>|`)
- append-only 不撤回,更正 = 追加新行注明
- 大内容走 files 上键,流里放键引用;频道不做请求应答

## 示例

```bash
streams ls
streams room fleet 回执-批X完成
streams dm node-b-agent-1 私信验证
cat build.log | streams append room/build
```

## 边界

- rooms/tasks 子命令已废弃(调用回 usage 指向新命令);agents/desks/machines 消息与读屏归 hc 原生命令
- 旗标全集以 `streams --llms` 为准(真源在 agent-primitives 仓)
