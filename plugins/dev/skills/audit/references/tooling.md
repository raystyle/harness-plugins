# audit 四语言工具对照(七覆盖面 × Go/Rust/Python/TypeScript)

七覆盖面的落地面因语言而异;选工具先过准入门槛(星数/活跃/维护)。判例:coverage 只证"到过"不证"验过"(cargo-mutants README),**分支覆盖 + mutation + 负例**才是验证,行覆盖只是下限。遥测(tlm/OpenObserve)是语言无关的记录仪,混沌注入跨语言通用。

## 每语言工具面

| 面 | Go | Rust | Python | TypeScript |
|---|---|---|---|---|
| 代码覆盖(分支) | `go test -coverprofile` + `go tool cover`(内置);分支面 go-cover-treemap 可视 | `cargo llvm-cov`(标准);tarpaulin 备选 | `coverage.py`(`pytest --cov`,内置分支开关 `--cov-branch`) | istanbul/c8(nyc 继任);vitest 内置 `--coverage` |
| mutation | go-mutesting(弱维护,门槛不过→手动 mutation 判例) | **cargo-mutants**(1.4k,半活跃,可用) | **mutmut**(1.6k,活跃) | **StrykerJS**(3.4k,活跃) |
| 混沌(进程内) | failpoint(go-zero/pingcap failpoint 注入,生产级先例) | 手动判例(断依赖/坏 JSON 喂入) | pytest monkeypatch/`requests-mock` 断依赖 | vitest mock/MSW 断网面 |
| 混沌(基础设施) | Chaos Mesh(K8s,3k+)同构四语言 | 同左 | 同左 | 同左 |
| 性能基准 | `go test -bench`(内置) | criterion(事实标准) | pytest-benchmark | vitest bench/tinybench |
| 属性/边界 | go fuzz 内置(rust 同) | `cargo-fuzz`(libFuzzer) | hypothesis(属性测试事实标准) | fast-check(属性测试标准) |

## 覆盖面 → 工具映射判据

- 行/分支:各语言内置或事实标准工具,产出数字仅作 baseline
- **mutation = 测试盲区探针**(每语言头部工具:Rust cargo-mutants / Python mutmut / TS Stryker / Go 弱→手动)
- 正负覆盖:工具不管,靠用例设计(等价类表 + 负例清单)——工具无法替代
- 边界/输入输出:hypothesis/fast-check 属性测试自动枚举(Python/TS);Go/Rust 用 fuzz
- 需求映射:无工具承载,traceability 表手维(vault audit/ 笔记)
- 未知分类:无工具承载,记录驱动(audit 流程第 3 步 classify 产出)

## 各语言入口命令

```bash
# 代码覆盖
go test ./... -coverprofile=cover.out && go tool cover -func=cover.out
cargo llvm-cov --branch            # 分支优先
pytest --cov=mypkg --cov-branch --cov-report=term-missing
vitest run --coverage.enabled --coverage.branches 100

# mutation(盲区探针)
cargo mutants -f crates/harness-call/src/hookctl.rs
mutmut run
stryker run
# Go:无强工具,手动判例——改断言/边界看测试红不红

# 属性/边界(自动等价类)
cargo-fuzz --fuzz-target xxx || pytest --hypothesis-... || fast-check
```

## 判例

- coverage 数字绿 + mutation 存活 = 高危盲区(测过但没验)
- mutation 全流程跑太慢:CI 上增量跑(只测 PR 改动面,全量跑 dev 分支)——cargo-mutants CI 章节同款策略
- Go 无强 mutation 工具是缺口实情:照"手动 mutation 判例"走(改边界/断言看红绿),不硬凑工具
