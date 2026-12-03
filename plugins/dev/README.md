# dev — 开发体系插件(先例实现 + 自省改进 + 规则养成 + 合规扫描 + 生产遥测)

## skill

| skill | 用途 |
|---|---|
| adr | 需求驱动先例实现:理解需求 → gh-mcp 三层检索(项目/代码/坑史:bug、测试用例、提交历史)→ 坑清单 → 对照先例实现(库优先于自研)→ 决策留档 |
| refine | 存量改进(improve):现状盘点 → 先例长处/不足对照 → 差距三档(吸收/改进/自创)→ 换新落地 + 基线对比验证 |
| spec | 规则规范(spec/RFC 形):每代码文件对齐 rule;①覆盖盘点(缺口/过时/重叠)②先例对照起草 ③渐进格式 ④三线持续改进 |
| lint | 项目合规扫描:目录结构/文件/文档内容三层,harness-call evo lint + alint + rumdl 四道门,逐发现裁定(修/立规/基线)+ 红绿纪律 |
| gov | 治理项目(governance):按插件形态盘点→基线→接线→对拍→消融;hook/文档/结构三面;五役判例内置 |
| mcp2cli | MCP 服务器原生化 CLI 使用指导:YAML 绑定→类型化命令→--json 信封/CI 模式→profile 覆盖 |
| tlm | 生产环境遥测接入与分析(telemetry 缩写):OTel SDK 埋点部署 → openobserve MCP 查询(schema-first SQL)→ 线上真实流量定位慢路径/错误热点/性能回退 → 修复清单进开发流程 |

## 三 skill 循环(adr → spec → refine → adr)

```text
adr(新需求,先例实现)──产新代码──▶ spec(规则规范查漏)
   ▲                                   │
   │                                   ▼ 约束实现
   └── 方向性决定留档 ◀── refine(存量改进,先例对照)
```

代码长成后 refine 对照先例改进;改进产出由 spec 补规则、方向决定回 adr 留档;规则约束下一轮 adr 实现。循环体,不是三个孤岛。

## 自持远程 MCP(openobserve)

`SearchSQL` / `GetLatestTraces` / `StreamList` / `StreamSchema`(`.mcp.json` 注册,私有网络部署,连接变量见 telemetry skill)。

## 边界

- evo 循环工具(`harness-call evo trace/graph/lint`)在 config 插件的 harness-call 二进制内,各项目自持 `.claude/evo.json` 使用;流程面不在本插件
- GitHub 检索与对话历史在 context 插件
