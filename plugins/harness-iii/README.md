# harness-iii — iii 总线使用

单 skill **iii-cli**:iii CLI 即总线 CLI——`iii call` 直调引擎上任何函数,`iii observe` 订阅事件源。

| 面 | 要点 |
|---|---|
| 连接 | III_URL 显式 `ws://iii-engine.ts.d3fend.cn:80`(无端口默认 49134 必超时,头号坑) |
| 命名域 | ccoe 域函数要 `-n ccoe`(herdr/note/grok/memory/directory);两机 wrapper 已配,CC 内置 bash 显式带 |
| call 五硬规则 | 参数真名先查 `--help` / value 先试 JSON / `--json` 浅合并 / 长函数 `--timeout-ms` / 报错读尾 |
| 平台引号 | cmd 吃嵌套引号;pwsh JSON 单引号失效走转义形 |
| observe | 事件源是私有函数(herdr::on-event / note::on-changed),`--once` 单批 |
| 函数速查 | herdr 23(mesh)· note 19(知识库)· grok 7(研究员)· memory 20(记忆)· directory 42(发现) |

官方通用手册:`iii call -n ccoe directory::skills::get id=iii`(本 skill 讲舰队实况,两不互替)。
