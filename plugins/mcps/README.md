# mcps — MCP 注册中心插件

远程 MCP 的安装配置归口。**SKILL 与 MCP 分离**:本插件只做 MCP 注册面(`.mcp.json`),使用流程归宿主插件——gh-mcp 用法在 [context](../context/README.md) 的 gh-research skill,openobserve 查询在 [dev](../dev/README.md) 的 tlm skill,mcp2cli CLI 用法在 dev 的 mcp2cli skill。

## MCP 注册(.mcp.json)

| server | 端点 | 认证变量 |
|--------|------|----------|
| gh-mcp | `http://<GH_MCP_HOST>:8080/mcp` | `GH_MCP_BEARER_TOKEN` |
| openobserve-mcp | `<OPENOBSERVE_URL>/api/<OPENOBSERVE_ORG>/mcp` | `OPENOBSERVE_AUTH_TOKEN` |

连接变量放用户 settings.json env,不进本仓。gh-mcp 与 openobserve 服务端走 LAN 部署([ohmymcp](https://github.com/raystyle/ohmymcp) fleet)。

## SKILL 归宿(分离面)

| MCP | 使用 skill | 宿主插件 |
|-----|-----------|---------|
| gh-mcp | gh-research(官方流程:检索七工具 + graph 知识图三件套) | context |
| openobserve-mcp | tlm(schema-first 查询道 + 埋点部署) | dev |
| mcp2cli | mcp2cli(YAML 绑定 → 类型化命令 → --json 信封) | dev |
