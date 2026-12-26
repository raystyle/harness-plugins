---
type: Repo
name: testng-team/testng
role: reference
---

testng 仓 CLAUDE.md 的 Long-running commands 纪律(与我们同立场的唯一大仓先例)。

## 定位

Java 测试框架仓,CLAUDE.md 有专门的 Long-running commands 节。

## 贡献

立场:长命令一律 `run_in_background: true`,不用显式 timeout。硬论据:Bash 工具文档最大 timeout 是 600000ms 且更大值被静默 clamp——`timeout: 900000` 看似 15 分钟实为 10 分钟,而冷构建实测 8m17s,10 分钟不是安全余量。后台无上限,不占回合,完成时再唤醒。实测数据支撑:冷构建 8m17s/热构建 5m43s~6m48s。

## 裁定

ADOPTS:与我们 bash skill 的 run_in_background 纪律一致,且 600s clamp 硬论据可吸收进 skill(我们的 ~10s 阈值 + 120s 默认超时打僵尸论据之外再添一条)。
