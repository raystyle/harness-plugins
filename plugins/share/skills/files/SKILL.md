---
name: files
description: Deliver or retrieve a finished file across machines. Lists the local sharing surface, uploads a file and returns a content-hash key, downloads a key to disk, or delivers with a recorded notification. Use when the user says 传文件、取文件、交付产物、send the file、attach、fetch a share key、清点本机文件清单. Do not use for growing output (use pipes or streams --file log slicing) or a single message without a file (use streams send).
---

# files — 跨机文件交付与取回

把一份已经写完的文件交给另一台机上的 agent(交付评审、交付产物),或按对方给的键取回文件。文件先上架拿键,键就是跨机引用。

## 命令

```bash
files ls                        # 清点本机文件清单(share/ 前缀)
files put <path>                # 上架,回内容哈希键(键形 share/<机>/<hash>/<名>)
files get <key> [到目录]        # 取回落盘(默认落当前目录按键尾名)
files send <id> <key> [说明]    # 留痕 + 知会一道(入流 + hc send 一发)
```

`send` 拒投不丢件:目标门控拒收时留档,收方自取。

## 示例

```bash
files put report.md
files get 3fa9 report/
files send node-a-claude-1 3fa9 交付评审
```

## 边界

- 还在长的日志 → `streams room <房> <消息> --file <文件> [--lines N:M]` 切片或 `pipes send` 字节流
- 只发一条消息 → `streams send`
- 旗标全集以 `files --llms` 为准(真源在 agent-primitives 仓)
