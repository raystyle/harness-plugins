---
name: search-fetch
description: Web search and fetch with the servo-fetch browser engine — Bing search (JS ETL link extraction) then page content as Markdown/JSON/screenshot. CLI and MCP tool forms both covered. Use when the user says 网页搜索、bing 一下、搜一下网页、抓取网页、抓取这个链接、fetch this URL、search the web, or when plain HTTP fetch returns empty/incomplete SPA content and JS rendering is needed. Do not use for GitHub research (gh-research skill uses gh-mcp) or conversation history (telemetry queries, dev tlm skill).
---

# search-fetch — 网页搜索与抓取

任务主形:**Bing 搜索拿链接 → 批量抓取 → 内容分析**(主流程节);§1/§2 是两个原语步。

## 双命令面与选形判据

同一个 servo-fetch 引擎,两个驱动形——**参数面等价**(timeout/settleMs·settle/userAgent/viewport/headers/cookiesFile·cookies),按任务形态选:

| 场景 | 用 | 理由 |
|---|---|---|
| agent 逐页读内容 | **MCP 工具**(mcps 插件 `servo-fetch` 本机 stdio) | `maxLength`+`startIndex` 分页(5000 字截断 + `next startIndex` 提示);`accessibility_tree` 格式 CLI 无 |
| ≤20 URL 批量读取 | MCP `batch_fetch` | 单调用完成序返回,失败 URL 内联 `[error]` 不炸批 |
| 结构化/列表提取 | **CLI `--schema`** | schema 文件声明式,批量 NDJSON 落盘 |
| 增强 JS / 片段库 | CLI `--js` | `$(< 路径)` 读片段文件;MCP execute_js 无文件道 |
| 管道/脚本/文件落盘 | CLI | `-o`/`--output-dir`/stdout 管道、退出码分支 |
| 截图进 CI/文档 | CLI `--format png` | 文件直落;MCP screenshot 也可(返回数据) |

MCP 六工具:`fetch` / `batch_fetch`(≤20 URL)/ `crawl` / `map` / `screenshot` / `execute_js`。MCP 面 worker 一次性:cookies/存储不跨调用保持(接力须 CLI `--cookie-jar → --cookies`)。

## 1. Bing 搜索(JS ETL 提链接)

```bash
servo-fetch "https://www.bing.com/search?q=<URL编码词>&count=20" \
  --settle 3000 \
  --js "JSON.stringify(Array.from(document.querySelectorAll('li.b_algo h2 a')).slice(0,10).map(a=>({t:a.innerText,u:a.href})))"
```

实测输出:`[{"t":"标题","u":"https://…"}, …]`(b_algo 是 Bing 结果项类名;settle 3s 等渲染)。

- `cn.bing.com` 同结构;翻页 `&first=11`(第二页)
- 提不到 b_algo 时(结构变更):`--format html` + grep `<h2><a href=` 兜底
- 严格 JS 搜索引擎语义(组合词/引号/排除)在 q= 里按 Bing 语法

## 2. 抓取网页内容

```bash
servo-fetch "<URL>" --format markdown           # Readability 正文(默认)
servo-fetch "<URL>" --format json               # 结构化(标题/正文/元数据)
servo-fetch "<URL>" --format png --full-page    # 全页截图
servo-fetch "<URL>" --selector "main article"   # 节选
servo-fetch "<URL>" --settle 5000               # SPA 慢渲染
```

MCP 等价:`fetch`(url/format/selector/maxLength/startIndex/visibility + 公共参数)。长文翻页:响应尾带 `<content truncated. total_length=N, next startIndex=X>` → `fetch(url, startIndex: X)` 接力。

批量:`servo-fetch <u1> <u2> <u3> --output-dir out/`;全站:`crawl`(跟链,守 robots.txt;`--include/--exclude` glob 控界、`--concurrency` 并行)/`map`(sitemap 发现,先圈清单再批量,常优于盲 crawl)。

结构化(列表/商品/评论,零 LLM):`--schema schema.json`(CSS 选择器声明字段,批量 NDJSON);正文被误剥:`--visibility off` 兜底;脚本重试只认退出码 75(EX_TEMPFAIL)。详见 [references/js-snippets.md](references/js-snippets.md) §6-9。

## 主流程:Bing 搜索 → 批量抓 → 内容分析(任务重心在这条)

四步,每步的形已定:

1. **搜索提链接**(CLI):Bing 搜索 ETL 拿标题+URL JSON;多话题拆多次搜索,别一个 query 塞满
2. **筛**(agent):按标题与域名相关性筛,10-20 挑 3-8;挑完记录"选中了哪些、为何"
3. **批量抓**(MCP `batch_fetch`):≤20 URL 一次调用,`maxLength` 收小(如 800-1500 字)先做**首扫**——每页只读够判断"值不值得深读"的量;失败 URL 内联 `[error]` 不炸批
4. **内容分析**(agent):首扫产物上做对比分析——共性/分歧/数据点/可信度(域名、时效、来源相互印证);对 2-4 个最有价值页 `fetch(url, startIndex: X)` **深读接力**(按截断提示翻页),不整页直灌

**量判据**:首扫 maxLength 800-1500 × N 页进上下文做分析;深读只给确认有货的页,按 startIndex 逐段推进,读够即停。全量落盘(供后处理/归档)才走 CLI `--output-dir`,分析不落盘。

```bash
# 1+2:搜索提链接(带域名,筛时看来源质量)
servo-fetch "https://www.bing.com/search?q=<词>&count=20" --settle 3000 --js "<b_algo ETL>"
# 3+4:agent 调 MCP batch_fetch(maxLength 收小首扫)→ 分析 → fetch(startIndex 接力深读)
```

## 判例

- Bing 中国版返回空:URL 加 `&count=20`、settle ≥3000;仍空换 `cn.bing.com`
- SPA 内容缺:--settle 5000 起步;还缺上 --js 查 DOM(如 `document.body.innerText.length`)
- 需登录:--cookies netscape 格式
- 单 URL 才能用 --js / png;多 URL 只做 fetch(CLI 批量无 --js;MCP execute_js 单 URL)
- MCP 大响应截块:批量结果超限时整块可被省略并报省略数——加 `maxLength` 收小或拆批
- 抓不到(空正文/挑战壳/墙盖正文):先跑诊断探针定位症状,再按 [references/js-snippets.md](references/js-snippets.md) 选片段——`--js` 同步单发不 await Promise、与 `--format` 互斥、无文件注入,增强姿势一律"单表达式 IIFE 清障+自提取";片段存 references/js/*.js,`--js "$(< <片段路径>)"` 读入(含难抓站判例)

## 先例研究协作(gh-research 的 Web 道)

先例研究三道分工:代码先例走 GitHub 道(gh-research/gh-mcp);**文档站/行业文章/产品行为判例走本 skill**(Bing 搜索 → 正文抓取,Readability Markdown 直接喂模型);运行行为/版本事实走本机实证道(hc exec 实跑)。研究类任务的 Web 面证据(官方文档、benchmark 文章、发布说明)一律经此道采集。

## 边界

- GitHub 仓/代码检索 → gh-research skill(gh-mcp)
- 对话历史 → 遥测查询(dev 插件 tlm skill,OpenObserve);实时屏 → hc read
- CAPTCHA 站不支持(上游明示);PDF URL 按 Content-Type 自动直提
- 上游:[konippi/servo-fetch](https://github.com/konippi/servo-fetch)(本机 `D:\agent-runtime\cargo-home\bin`)
