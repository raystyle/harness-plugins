---
type: File
name: claude-exe-monitor-semantics
---

Monitor 工具官方语义(从 claude.exe 2.1.337 二进制抽串实锤)——bash skill 的 watch 部分校准依据。

## 机制

①定位：事件驱动观察器，脚本与 Bash 同 shell 环境，stdout 每行 = 一条会话消息(200ms 内行自动合并)，exit 结束观察，TaskStop 可提前取消。
②选择纪律：过滤要选「你会采取行动的行」而非「只报喜」；禁止管道原始日志；事件过多的 monitor 会被自动停止。
③生命周期硬约束：**monitor 只在你工作期间可靠，回复后随时可能停(通常一分钟内)**——长时无人值守监听不能依赖 monitor，那是常驻脚本/引擎会话形的活。
④主会话 sleep 已被 block：条件等待用 Monitor until-loop(`until <check>; do sleep 2; done`)；后台 agent 里不能用 run_in_background，条件等待用前台有界 until(在自身 timeout 内结束)。
⑤监控形态三分：一次性完成通知(run_in_background)/已知终点的逐事件(monitor 发行后退出)/无限期持续监听(monitor 不限界，但受生命周期约束)。

## 角色

bash skill 0.2.0 的 Monitor 节校准源：补充三条官方细节(输出选择纪律/自动停止反压力/生命周期边界)。
