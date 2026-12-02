# dev — openobserve 遥测专精插件

单 skill(telemetry)+ 自持 openobserve 远程 MCP,专注生产环境可观测性。

## skill

| skill | 用途 |
|---|---|
| openobserve | 生产环境遥测接入与分析:OTel SDK 埋点部署(各语言 + 环境变量接线)→ openobserve MCP 查询(schema-first SQL)→ 线上真实流量定位慢路径/错误热点/性能回退 → 修复清单进开发流程 |

## 自持远程 MCP(openobserve)

`SearchSQL` / `GetLatestTraces` / `StreamList` / `StreamSchema`(`.mcp.json` 注册,私有网络部署,连接变量见 telemetry skill)。

## 边界

- evo 循环工具(`harness-call evo trace/graph/lint`)在 config 插件的 harness-call 二进制内,各项目自持 `.claude/evo.json` 使用;流程面不在本插件
- GitHub 检索与对话历史在 context 插件
