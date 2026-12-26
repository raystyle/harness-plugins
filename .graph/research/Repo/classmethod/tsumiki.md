---
type: Repo
name: classmethod/tsumiki
role: reference
---

日本 Classmethod 的 dev-* 编排仓,最完整的任务编排 skill 先例。

## 定位

dev-* skill 族(dev-context → dev-plan → dev-run)的编排仓,dev-run 是核心:按 Plan 文件范围内任务自动执行 impl → verify → debug 循环。

## 贡献

①架构:任务=文件(docs/dev/plans/<name>/001.md 等带 status/dependencies/estimated_complexity),dev-run 读范围→逐任务委派 impl 子代理→错误走 debug 子代理→全部完成走 verify;②依赖管理:范围外依赖检查(status=done 放行,否则问用户);③子代理约束:子代理无 Task 工具(嵌套限制),用 TaskCreate/TaskUpdate 在主会话管理,子代理只用 Glob/Grep/Read;④context.md 嵌入子代理 prompt 最小化文件读。

## 裁定

参考架构:任务文件化+依赖检查+子代理编排的完整形——若我们要做「按清单自动执行」的编排 skill,这是模板。
