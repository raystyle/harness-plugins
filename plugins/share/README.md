# share — 搬运四域插件

files(文件)/ streams(持久流)/ pipes(实时字节)/ ports(端口映射)四域原语的薄壳 skill,真命令依赖 PATH 上的 agent-primitives 五入口 CLI。

## skill 一览

| skill | 域 | 动词面 |
|-------|----|--------|
| files | 文件域 | ls 清点搬运面 / put 推送上桌 / get 按键取回 / send 留痕知会 |
| streams | 流域(增量消息) | ls 列房间 / room 进房 / dm 私信 / append 追加 / send 入流叫人 |
| pipes | 实时字节域 | ls 列管道 / start 收听 / close 停 / send 直通对方 stdin |
| ports | 端口映射域 | ls 列映射 / start 起映射 / close 停 / fwd 本地转发 / send 留痕 |

## 环境前提

```bash
uv tool install git+https://github.com/raystyle/agent-primitives.git
```

装出五命令 files/streams/ctxs/ports/pipes(ctxs 归 context 插件的 skill 面)。引擎依赖按域:files/streams 基于 s5,pipes/ports 基于 tailcat;缺位时命令回 structured error 指路。

skill 均为薄壳:动词面 + 判读 + 示例,真源在 [agent-primitives](https://github.com/raystyle/agent-primitives) 仓(`--llms` 手册单源)。改动词面 = 先改 agent-primitives 再同步此仓 skill。
