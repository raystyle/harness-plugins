---
name: call
description: "iii bus function calling — call functions (herdr mesh, note knowledge base, grok research, memory, directory), observe event sources, wrapper and quoting rules per platform (zsh/bash/pwsh). Fleet facts: III_URL must be explicit ws://iii-engine.ts.d3fend.cn:80, namespace ccoe needs -n, long functions need --timeout-ms. Use when the user says iii、总线、调 worker、iii call、iii observe、派单给 grok、查 note 知识库, or an agent must operate herdr mesh / note / grok / memory / directory functions over the iii bus. Do not use for writing a new worker (iii-worker skill)."
---

# call — iii 总线函数调用(舰队实况)

一句话:**iii CLI 即总线 CLI**——所有 worker、agent、工具都是引擎上的函数(`service::name`),`iii call` 直调任何函数,`iii observe` 订阅事件。官方通用手册(权威参考,引用不照抄):`iii call -n ccoe directory::skills::get id=iii`。

## 连接(头号坑)

**III_URL 必须显式 `ws://iii-engine.ts.d3fend.cn:80`**——不带端口会默认 49134,必超时:

```bash
export III_URL="ws://iii-engine.ts.d3fend.cn:80"   # bash/zsh
setx III_URL "ws://iii-engine.ts.d3fend.cn:80"     # Windows(新进程生效)
```

未设 env 时可用 `--engine ws://iii-engine.ts.d3fend.cn:80` 单次调用覆盖。会话早于 env 设置时(进程继承旧环境),shell `export` 或新终端取用户 env 再导。

## wrapper 与平台差异

两台机已配 wrapper(自动对 `call`/`observe`/`trigger` 补 `-n ccoe`,已有 `-n` 不动):Mac zsh 的 `~/.zshrc` / Mac bash 的 `~/.bashrc` / Win pwsh 的 `iii-wrapper.ps1` 加 `$PROFILE`。**Claude Code 内置 bash 无 wrapper**——显式 `-n ccoe` 是最稳形,本文示例一律带。

**引号规则(最高频平台坑)**:Win cmd 吃嵌套引号和双横线开头的词;JSON 单引号形(`--json '{"a":1}'`)在 pwsh 失效。安全形:

- bash/zsh: `iii call -n ccoe <fn> key="带空格 值"` 与 `--json '{"search":"x"}'` 原样
- pwsh: kv 引号可省,payload 走 `--json '{\"search\":\"x\"}'` 转义形
- cmd: payload 参数用文件或 pwsh 中转,不嵌套引号

## call 语法与五条硬规则

```bash
iii call -n ccoe <fn> [key=value ...] [--json '<obj>'] [--timeout-ms N]
```

1. **参数真名先查**(`--help`,实测错误基线最高频):`terminal=` 不是 `t=`;`name=` 不是 `key=`;doc 写读要 `version=`;检索函数是 `query=` 不是 `statement=`。跑了才知道参数错 = 白跑一次,先 `iii call -n ccoe <fn> --help` 再调
2. **value 先试 JSON**:`lines=50` / `labels='{"env":"prod"}'`(对象/数组/布尔按 JSON 字面量)
3. **--json 与 kv 浅合并**:同键 kv 胜;`--json '{"search":"relate"}'` 做复杂检索
4. **长函数必须 --timeout-ms**(默认 30000):`grok::run`/`herdr::write::handoff` 这类 5-10 分钟任务给 `--timeout-ms 600000`;带流函数默认不限,显式设了才受制
5. **报错读尾**:`function_not_found` 报错尾行是 `It is registered in namespace(s): ccoe.`——漏 `-n ccoe` 的自愈指路;`invocation_failed` 带根因与 stacktrace 尾行

## 发现面

```bash
iii call engine::functions::list                    # 全函数清单(默认域)
iii call engine::functions::list --json '{"search":"resize"}'   # 搜索
iii call -n ccoe <fn> --help                         # 参数真名与 required
```

## 已装函数速查(全表面 ~440 函数 / 31 worker;回归 2026-12-25 实弹)

**五主 worker(ccoe 域,全要 -n ccoe):**

| worker | 函数面 | 用途 |
|---|---|---|
| herdr | `herdr::read::ls/get/screen/wait/machines/status/...` + `herdr::write::send/run/exec/file/handoff/...`(23)+ 私有 `herdr::on-event` | mesh 中控(终端/机器/派单收报) |
| note | `note::search/get/create/update/list/tags::*/graph/backlinks/vault::list/...`(19)+ 私有 `note::on-changed` | 知识库(笔记/研究/追踪;vault 实测 iii-dev/precedents) |
| grok | `grok::run`(阻塞单轮:prompt 或 messages)/ `grok::start/status/stop/sessions::list`(会话)+ 私有事件两个 | 研究员(两种入参都支持 `model/cwd/session_id/always_approve`) |
| memory | `memory::save/get/recall/list/pin/supersede/bank::*/rule::*/...`(20) | 跨会话记忆(list 要 bank;无 bank 时 bank_not_found,先 `bank::list`) |
| directory | `directory::skills::list(40)/get/download`、`directory::agents/kits/system-prompts::*`、`directory::registry::workers/kits::*`、`directory::search_functions`(42) | 能力发现与技能下载 |

**其余 ccoe 域 worker(挑读函数实测过):** harness(ask 会话,`harness::status` 要 `session_id`)· kanban(boards/activity/agent,project 实测空)· shell(`fs::ls` 等远端文件面+exec)· fp(函数式原语 batch/pipe 系列,要 `value` 参)· state(CAS 键值,`list` 要 `scope`)· secrets(凭据管理)· coder(代码检索)· judge(evaluate)· router(`models::list` 路由模型表)· provider(openai/anthropic/deepseek 图像等)· document(detect/ocr/to-markdown)· ui-runtime(open/close/fence,private 拒)· session/queue/http/context/cron/mcp-server/rbac-proxy

**default 域(免 -n):** `engine::functions::*`、`engine::workers::list`、`engine::logs::list`、`configuration::list`、`observability::*`、`sandbox::*`(沙箱文件/执行面,18 函数)。

**两类坑(回归实测):** ①私有函数直 call 报 FORBIDDEN(ui-runtime::fence/cron::on-tick)——只能 observe;②远端文件面(shell/document/provider 的路径参)在 worker 所在 pod 解析,本机路径形 `C:/...` 报 not found,传 `/...` 前注意 Git Bash 会 mangle 为 `C:/Program Files/Git/...`——用 `//` 前缀或 `--json` 传参防转。

## observe(事件面)

```bash
iii observe -n ccoe herdr::on-event --once          # mesh 事件批次(状态变化/报告/心跳)
iii observe -n ccoe note::on-changed --once         # 知识库变更
```

事件源是私有函数(只能 observe 不能 call);`--filter` 按事件字段过滤,`--once` 取一批即返。持续监听属程序化编排(脚本),会话内单批够用。

## 编排(不写 worker 的能力边界)

`iii call` 单条是**阻塞**的(CLI 等返回或超时;超时 CLI 先断,worker 侧结果拿不到)。非阻塞与编排按需求选层:

| 需求 | 用 | 形态 |
|---|---|---|
| 流程串接 | bash 当调度器,逐步 `iii call` | 自己拆 `.value` 信封再喂下一步;隐参走 `III_CALL_DEFAULTS`(键=命名空间,如 `ccoe.fp::size.value`) |
| 引擎侧变换链 | `fp::pipe`(依赖链)/ `fp::batch`(并行) | 一次调用串纯函数;**不能嵌套**(pipes do not nest);shell/coder 被拒(需 harness fs scope);只返 preview(≤8000 字符),全量要直调 |
| 副作用 | `shell::exec` / `state::set` / `iii::durable::publish` / `compose::add` | 直调即达;exec 的 stdin 是 JSON 字段非进程 stdin,timeout_ms 超时杀进程返回 `timed_out: true` |
| 非阻塞长任务 | `shell::exec_bg` + observe `shell::on-job-finished` | 后台执行,完成事件泵通知 |
| 队列(发布即走) | `iii::durable::publish`(topic+data) | 返回 receipt;消费方异步;`queue::define` 定义函数队列(重试/并发/fifo) |
| 有状态会话 | `grok::start`/`harness::spawn` 等会话形 | 起完拿 id,轮询或收事件 |

**做不到的(必须写驻留 worker)**:进程退出后仍持续的反应——cron 定时、state 变更响应、队列消费。CLI 的 observe 随进程退出即拆订阅,`engine::observers::*` 无 CLI 持久注册口;这类要 worker 里 `iii.observe` 常驻注册,或走 code-runner 脚本形(下节)。CLI 也无脚本/REPL/exec 子命令。

## 脚本 worker(code-runner,已部署)

**写 JS/Python 脚本即 worker,不写 Rust 不上 pod**:

```bash
# 一次性跑(沙箱:V8 isolate/CPython-WASM,无网络无 fs 无 npm/pip 包)
iii call -n ccoe code-runner::run lang=node code='return 2 + 2'   # → result: 4
# 保活 runtime:keep=true 返回 runtime_id,同 globals/scratch 复用
# 发布成持久总线函数(outlives runtime,全舰队可调)
iii call -n ccoe code-runner::register_function function_id=demo::greet lang=node   source='export async function handler(p) { return { hi: p.name } }' description="一句话"
iii call -n ccoe demo::greet name=iii        # → { "hi": "iii" }
iii call -n ccoe code-runner::teardown namespace=demo   # 拆(或按 runtime_id)
```

- 脚本内有 **`iii` 全局**:`await iii.call({function_id, payload})` 调总线任何函数、`iii.observe(source, target)` 事件驱动、`iii.registerFunction(id, handler)` runtime 内临时函数——**持久反应(cron/state/队列)可用 code-runner 脚本承载**,不必写 Rust worker
- source 形:node 是 `export async function handler(payload)`,python 是 `def handler(payload)`
- 输出帽:result 32KB / stdout+stderr 16KB(超限整体替换成标记,不截断);`result` 直接回返回值
- 失败语义:脚本报错是响应(exit_code/stderr)不是总线错误;只有基建错(超时/资源杀)才报 error

## 边界

- 本 skill 专注函数使用(call/observe);worker 开发(Rust SDK/装配/部署)另行成 skill,不在本面
- 官方通用语义(observe 深机制/Enqueue/observer 契约/TS SDK)→ 官方底稿 `directory::skills::get id=iii`,本 skill 不复述
