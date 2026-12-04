# mcps — MCP 注册中心插件

远程 MCP 的安装配置归口。**SKILL 与 MCP 分离**:本插件只做 MCP 注册面(`.mcp.json`),使用流程归宿主插件——gh-mcp 用法在 [context](../context/README.md) 的 gh-research skill,openobserve 查询在 [dev](../dev/README.md) 的 tlm skill,mcp2cli CLI 用法在 dev 的 mcp2cli skill。

## MCP 注册(.mcp.json)

| server | 形态 | 端点/命令 | 认证变量 |
|--------|------|----------|----------|
| gh-mcp | 远程 http | `http://<GH_MCP_HOST>:8080/mcp` | `GH_MCP_BEARER_TOKEN` |
| openobserve-mcp | 远程 http | `<OPENOBSERVE_URL>/api/<OPENOBSERVE_ORG>/mcp` | `OPENOBSERVE_AUTH_TOKEN` |
| servo-fetch | 本机 stdio | `servo-fetch mcp` | 无(二进制即服务) |
| brain-md | 远程 http | `http://<BRAIN_MD_HOST>:3000/mcp` | 无(尾网信任域;多用户开密码时走金库) |

连接变量放用户 settings.json env,不进本仓。gh-mcp 与 openobserve 服务端走 LAN 部署([ohmymcp](https://github.com/raystyle/ohmymcp) fleet);servo-fetch 走本机二进制(`cargo install` / [上游 install.sh](https://github.com/konippi/servo-fetch),无凭据),页工具跑在一次性 worker 里,会话不跨调用保持。

## SKILL 归宿(分离面)

| MCP | 使用 skill | 宿主插件 |
|-----|-----------|---------|
| gh-mcp | gh-research(官方流程:检索七工具 + graph 知识图三件套) | context |
| openobserve-mcp | tlm(schema-first 查询道 + 埋点部署) | dev |
| servo-fetch | search-fetch(MCP 六工具 + CLI 片段库) | context |
| brain-md | —(agent 第二大脑 vault:Obsidian 兼容 .md + git 审计;运维真源见 [herdr-ccoe](https://github.com/raystyle/herdr-ccoe) ccoe_cli/infra/brain/) | — |
| mcp2cli | mcp2cli(YAML 绑定 → 类型化命令 → --json 信封) | dev |
