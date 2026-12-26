---
name: bash
description: "Bash tool discipline in Claude Code — classify commands before running: blocking vs non-blocking, stateful vs stateless; use run_in_background for long/one-shot completion (you get notified when done), Monitor for event-driven watching, plain foreground only for fast stateless commands. Windows paths in Git Bash need forward slashes (D:/repos not D:\\repos). Use when the user says bash 命令、后台命令、阻塞、非阻塞、长命令、watch、监控输出, or when about to run a command that takes longer than ~10 seconds or loops forever. Do not use for iii bus calls (call skill) or git workflow questions."
---

# bash — CC 工具内的 bash 命令纪律

一句话:**前台工具槽是稀缺资源**——每条 Bash 命令先分类再执行:快且无状态的才上前台;长任务走 `run_in_background`,持续观察走 Monitor(watch 工具),永不把「跑不完」的命令裸放前台。

## 命令分类(执行前先问自己)

### 阻塞 vs 非阻塞

| 形 | 判据 | 正确做法 |
|---|---|---|
| **快命令(<10s)** | ls / cat / rg / git status / 单元测试 | 直接前台跑 |
| **长命令(≥10s)** | 构建 / 全量测试 / 安装依赖 / 大文件传输 | Bash 工具 `run_in_background: true`——完成即通知,不占槽 |
| **永不退命令** | server / watch / tail -f / observe 流 | 前台必僵尸:改 Monitor 工具形(until-loop),或后台 + 通知 |

**铁律**:预计超过 ~10 秒的命令一律 `run_in_background`。论据:①工具超时(默认 120s)会把前台命令打成后台僵尸——你既看不到结果又占着进程;②Bash 工具 timeout 硬顶 600000ms 且更大值被静默 clamp(testng 实测判例:`timeout: 900000` 读着像 15 分钟实为 10 分钟,而冷构建 8m17s)——显式加 timeout 不解决问题,后台无上限且完成即通知。

### 有状态 vs 无状态

| 形 | 判据 | 注意 |
|---|---|---|
| **无状态** | 查询/读文件/git status——跑 N 次结果一致 | 可随意重跑,失败重试无副作用 |
| **有状态** | 安装/写入/启动服务/发送——改变世界 | 重跑前先想后果;失败后先查状态(半完成态)再决定重跑还是修复 |

有状态命令失败 ≠ 可以直接重跑:先看它留下什么(半装的包、半写的文件、起了一半的进程),清干净或接着修,不做无脑 retry。

命令被工具超时打成后台后 ≠ 任务失败:进程还在跑(超时只是前台断开)——先查它的半完成态(输出文件/进程存活/已产出物),再决定等完、接手还是清理,不盲目重启长任务。

## run_in_background(后台跑长命令)

Bash 工具参数 `run_in_background: true`:

- 完成时自动收到通知(不用轮询);输出写到文件,随时可查
- 适合:cargo build --release / npm install / 全量测试 / 任何 ≥10s 的一次性任务
- 不适合:需要立即拿结果的命令(那就前台)或永不退的命令(那用 Monitor)

## Monitor(观察持续输出)

等一个条件出现(构建完成、端口就绪、日志出现关键字)用 Monitor 工具的 until-loop 形:

```
until grep -q 'listening on' server.log 2>/dev/null; do sleep 2; done; echo "ready"
```

**Monitor 三分形态**(按观察需求选):

| 需求 | 形 |
|---|---|
| 一次性任务完成通知 | 不用 Monitor——`run_in_background`(完成推送) |
| 已知终点的逐事件(如逐个测试文件出结果,套件跑完停) | Monitor + 发行后自动退出的命令 |
| 持续监听(每次 ERROR 行都报) | Monitor + 不限界命令——但受生命周期约束(见下) |

**Monitor 纪律**(官方语义):

- 输出选择:每行 stdout = 一条会话消息——过滤选「你会采取行动的行」而非「只报喜」;禁止管道原始日志;事件过多会被**自动停止**(反压力,收得更紧再起)
- 生命周期边界:**monitor 只在你工作期间可靠,回复用户后随时可能停(通常一分钟内)**——长时无人值守监听不靠 monitor,那是常驻脚本/引擎会话形的活(iii grok::start 等)
- 主会话裸 sleep 被 block:条件等待就是 Monitor until-loop;后台 agent 内不能用 run_in_background,条件等待用前台有界 until 循环(在自身 timeout 内必结束)

**并行任务技巧**(questdb 判例):两个独立任务(如 head/base 两 worktree 各跑探测)在**单次 shell 调用**里起 + `wait`——不用多工具调用占多槽。

## Windows / Git Bash 路径

- 盘符路径一律正斜杠:`D:/repos/x` 不是 `D:\repos\x`(反斜杠是转义符)
- hook 会自动改写(bash-fix-win-paths 规则),但自己的命令直接写对更快
- `/tmp` 是 MSYS 的 /tmp 不是 C:/tmp;跨工具传路径用 `cygpath -m` 转换

## 判例(本仓实战)

- cargo build --release(~10s)→ run_in_background
- `iii call` 长函数 → 引擎侧会话形(grok::start 等)或 run_in_background,不裸前台(iii-guard 规则的历史来源)
- dev server 起动 → Monitor until 端口就绪,不 tail -f 裸前台
- pip install 失败 → 先查半装状态再决定,不无脑重跑
