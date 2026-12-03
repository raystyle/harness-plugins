# dev — 开发体系插件(先例实现 + 自省改进 + 规则养成 + 合规扫描 + 生产遥测)

## skill

| skill | 用途 |
|---|---|
| adr | 需求驱动先例实现:理解需求 → gh-mcp 三层检索(项目/代码/坑史:bug、测试用例、提交历史)→ 坑清单 → 对照先例实现(库优先于自研)→ 决策留档 |
| reflect | 存量代码自省:意图线 + 事实线盘点病灶 → gh-mcp 找业界领先先例,分析长处与不足 → 差距三档(吸收/改进/自创)→ 换新落地 + 基线对比验证 |
| evo | 意图轨迹分析:每个代码文件为什么改、错在哪(harness-call evo trace + git 事实线)→ 规则覆盖扫描 → 缺规则告警 → 规则按固定格式(祈使句一行一纪律,正文 ≤60 行)渐进养成;rule 即路径域 skill |
| lint | 项目合规扫描:目录结构/文件/文档内容三层,harness-call evo lint + alint + rumdl 四道门,逐发现裁定(修/立规/基线)+ 红绿纪律 |
| gov | 治理项目(governance):按插件形态盘点→基线→接线→对拍→消融;hook/文档/结构三面;五役判例内置 |
| mcp2cli | MCP 服务器原生化 CLI 使用指导:YAML 绑定→类型化命令→--json 信封/CI 模式→profile 覆盖 |
| tlm | 生产环境遥测接入与分析(telemetry 缩写):OTel SDK 埋点部署 → openobserve MCP 查询(schema-first SQL)→ 线上真实流量定位慢路径/错误热点/性能回退 → 修复清单进开发流程 |

## 三 skill 循环(adr → evo → reflect → adr)

```text
adr(新需求,先例实现)──产新代码──▶ evo(规则查漏补全)
   ▲                                   │
   │                                   ▼ 约束实现
   └── 方向性决定留档 ◀── reflect(存量改进,先例对照)
```

代码长成后 reflect 对照先例改进;改进产出由 evo 补规则、方向决定回 adr 留档;规则约束下一轮 adr 实现。循环体,不是三个孤岛。

## 自持远程 MCP(openobserve)

`SearchSQL` / `GetLatestTraces` / `StreamList` / `StreamSchema`(`.mcp.json` 注册,私有网络部署,连接变量见 telemetry skill)。

## 边界

- evo 循环工具(`harness-call evo trace/graph/lint`)在 config 插件的 harness-call 二进制内,各项目自持 `.claude/evo.json` 使用;流程面不在本插件
- GitHub 检索与对话历史在 context 插件
