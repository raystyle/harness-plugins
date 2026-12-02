---
name: mcp2cli
description: Drive MCP servers as native CLI tools with mcp2cli — bind any MCP server with a YAML config, get typed verb commands with schema-derived flags, --json envelopes for agents, and script-safe exits. Use when the user wants to call an MCP server from the shell or a script (不用 MCP 客户端、测试 MCP 服务器、在 CI 里编排 MCP 工具、shell 里调 MCP、把 MCP 工具接进 agent), or asks how mcp2cli works. Do not use for writing or modifying the mcp2cli source itself (that is the mcp2cli repo's fork skill) or for servers already reachable through harness plugins.
---

# mcp2cli — MCP 服务器原生化 CLI

把任意 MCP 服务器变成原生命令行:工具→动词、资源→名词、prompt→工作流。一个二进制 + 一份 YAML 绑定 = 任意服务器。agent 在 shell 里调 MCP 工具、CI 编排 MCP 操作的标准道。

## 绑定(一次性)

```bash
mcp2cli config init --name demo --endpoint http://localhost:3001/mcp
mcp2cli use demo
mcp2cli ls            # 发现能力 → 生成命令清单
mcp2cli ping          # 活性
```

绑定配置 YAML(带鉴权/DNS 防护时):

```yaml
server:
  endpoint: http://localhost:3001/mcp
  headers:                 # 静态头注入(fork 新增;可钉 Host 过 rebinding 防护)
    Host: localhost
```

## 使用(每个工具都是子命令)

```bash
<server> <tool> --flag value        # flag 从 JSON Schema 自动推导
<server> --json <tool> ...          # JSON 信封,程序解析
<server> get <resource-uri>         # 资源读取
```

| Schema | flag | 例 |
|---|---|---|
| string | `--name <TEXT>` | `--message hello` |
| integer/number | `--count <INT>` / `--rate <NUM>` | `--steps 5` |
| boolean | `--flag` | `--include-image` |
| enum | `--kind <A\|B\|C>` | `--level error` |
| array | `--tags <VAL,...>` | `--labels bug,urgent` |

点号工具名自动嵌套:`draft.create` → `<server> draft create`。

## agent/CI 面

- `--json`:结构化信封(程序消费);`--output ndjson` 流式
- 退出码语义 + `--non-interactive`(不弹 elicitation,失败即退)+ `--input-json '<json>'`(CI 喂答案)
- `--timeout <SECONDS>` + `--background`(后台 job,`jobs` 命令管理)
- 管道友好:`<server> --json doctor | jq '.data.server'`

## 命名与分组(profile 覆盖层)

协议名晦涩时,YAML `profile:` 覆盖层重命名/分组/隐藏命令——对外呈现业务词汇,协议词不外泄。

## 与本仓的关系

- mcp2cli 是 Windows 支持 fork(上游 mcp2cli/source-code 不支持 Windows daemon);部署与 fork 改动清单见 [raystyle/mcp2cli](https://github.com/raystyle/mcp2cli) README
- 遥测默认关(ADR-001);legacy-sse 已实现(ADR-002)
- 体系治理与全量验证走 `harness-call lint / graph`(clean skill)
