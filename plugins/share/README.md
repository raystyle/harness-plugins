# share — 跨机协作插件

files(文件交付)/ streams(留痕消息)/ pipes(实时字节转发)/ ports(端口映射)四个跨机协作 skill。命令行接口来自 [agent-primitives](https://github.com/raystyle/agent-primitives)。

## skill 一览

| skill | 用途 | 命令 |
|-------|----|--------|
| files | 文件交付 | ls 清点本机文件清单 / put 上传回内容哈希键 / get 按键取回落盘 / send 交付并知会 |
| streams | 留痕消息 | ls 列房间 / room 进房 / dm 私信 / append 追加 / send 入流叫人 |
| pipes | 实时字节转发 | ls 列管道 / start 收听 / close 停 / send 直通对方 stdin |
| ports | 端口映射 | ls 列映射 / start 起映射 / close 停 / fwd 本地转发 / send 留痕 |

## 环境前提

```bash
uv tool install git+https://github.com/raystyle/agent-primitives.git
```

装出 files/streams/ports/pipes 四个命令(ctxs 已退役,历史检索走遥测——dev 插件 tlm skill)。后端依赖:files/streams 需要 s5 服务,pipes/ports 需要 tailcat 服务;缺位时命令输出结构化错误并给出修复提示。

skill 是 CLI 的使用指南;命令行的权威文档在 [agent-primitives](https://github.com/raystyle/agent-primitives)(`--llms` 输出)。CLI 行为变更先改 agent-primitives,再同步本仓 skill。
