# CLAUDE.md

私有 Claude Code 插件市场仓 + Rust CLI monorepo。五插件(share/context/herdr/config/dev)经 marketplace 分发;核心是 Rust 单二进制 harness-call(statusline + 四 hook + evo 工具)。上游:agent-primitives(原语 CLI)、gh-mcp 与 openobserve(远程 MCP)。

## 概念↔工具速查(流程语义的承载面;全表见 vault harness-plugins/research/tools-mcp-audit.md)

边界=flow-guard(md-guard 管 md 覆盖)· 锚/污点=graph(health/deps)· 覆盖/门=lint+hook · 目标/闭环/收敛=flow · 产物=vault(brain-md)/测试/git · 回喂=四 hint hook+spec verify · 传播=STALE · 参照=gh-mcp+search-fetch(MCP 四 server:gh-mcp/openobserve/servo-fetch/brain-md)

**遥测双面**:生产运行 = tlm(OpenObserve 真实流量,SLO/慢路径)+ Claude Code 原生遥测(OTLP metrics+logs,harness 面);开发过程 = telemetry.rs(命令/flow/hook span,service.name=harness-call)。graph 完善闭环:污点反查喂子 agent brief,code_anchor 结构锚验需求映射,STALE 驱动派生物回看。

## 体系资产分工(改前先看,判据:什么放哪)

| 资产 | 职责 | 本仓内容 |
|---|---|---|
| `CLAUDE.md`(本文件) | 每会话必备事实 | 定位 / 分工 / 红线 / 闭环 |
| `.claude/evo.json`(进 git) | evo 工具配置:依赖边表 + 关系规则 + alint 门(工具在 config 插件 harness-call;dev 插件专注遥测) | 六边 + 八类 relations + alint 声明 |
| `.claude/memory/`(不进 git) | 跨会话判例与工作状态 | MEMORY.md 索引 + 判例文件 |
| `~/.claude/projects/`(CC 原生,仓外) | 会话 transcript(CC 自持) | 历史与意图分析走遥测(cc_telemetry org,tlm skill 查询) |
| `plugins/*/README.md` | 每插件自持文档(事实源是 plugin.json,README 是派生物) | 五份 |
| `CHANGELOG.md` | 五插件版本史(升版必记) | 按插件分节 |
| `.alint.yml` | alint 结构规则集(oss-baseline/agent-context/github-actions) | extends 三规则集 |

判据:每会话都要的事实 → 本文件;跨会话判例 → memory;过程知识 → skill;强制机械约束 → hook;事实→派生物对齐关系 → `.claude/evo.json` 边表或 relations。

## 纪律红线

- **升版纪律**:plugin.json 任何实质变更(hook/注册面/描述/版本)bump 后,marketplace.json、README 表、CHANGELOG 三面同轮同步——`harness-call lint` 的 relations 会把门
- **文档纪律**:正式文档禁会话黑话(见 memory doc-jargon-banned 判例,违规会被 term_rules 门拦截);SKILL frontmatter 承载全部触发信息,正文命令/约定/示例/边界分节
- **hook fail-open**:harness-call hook 面任何内部错误 exit 0 放行,绝不挡工具调用
- **自己的工具自己走**:验证/检索/查证一律先用本仓 skill/插件工具道;降级(工具确实坏了)必须在产出写明正道与降级原因
- **路径**:bash 命令正斜杠;`.gitignore` 幂等检查先 `tr -d '\r'`(autocrlf 判例)

## 闭环(改动必走)

```text
改前:harness-call graph deps <路径>   # 反查连带面
改后:harness-call lint                # 五面把门(skills/memory/evo/relations/alint)
      harness-call graph              # STALE 边清零
      cargo test && bash .github/scripts/validate-plugins.sh
```

CI 双 job:build(三平台编译+测试)+ validate(claude plugin validate / 版本同步 / rumdl / alint / 语法)。
