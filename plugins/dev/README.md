# dev — 开发运维插件(合规扫描 + 遥测 + CLI)

## skill

| skill | 用途 |
|---|---|
| lint | 项目合规扫描:目录结构/文件/文档内容三层,harness-call evo lint + alint + rumdl 四道门,逐发现裁定(修/立规/基线)+ 红绿纪律 |
| ship | 生产级封版检测:五道门(tests/lint/graph/validate/gitleaks 全历史密钥扫)聚合一屏报告卡 + verdict + LAN 接管命令块;flow DAG 把门(deps 未齐不许收口) |
| runtime | 本机运行时环境深度审计:winget 前置 + 五面(环境变量注册表双面/PATH 死段幽灵/profile 双 shell/缓存/runtimes 对账)→ 报告 + 批准后清理 + 验证闭环 |
| mcp2cli | MCP 服务器原生化 CLI 使用指导:YAML 绑定→类型化命令→--json 信封/CI 模式→profile 覆盖 |
| tlm | 生产环境遥测接入与分析:OTel SDK 埋点部署 → openobserve-mcp MCP 查询(schema-first SQL)→ 线上真实流量定位慢路径/错误热点/性能回退 → 修复清单进开发流程 |

## 归属说明

进化循环与治理(adr/spec/refine/gov)在 [evo 插件](../evo/README.md);本插件专注运维三件。

## 远程 MCP(openobserve-mcp)

`SearchSQL` / `GetLatestTraces` / `StreamList` / `StreamSchema`(注册面在 [mcps](../mcps/README.md) 插件,私有网络部署,连接变量见 tlm skill)。

## 边界

- evo 循环工具(`harness-call evo trace/graph/lint`)在 config 插件的 harness-call 二进制内,各项目自持 `.claude/evo.json` 使用;流程面不在本插件
- GitHub 检索与对话历史在 context 插件
