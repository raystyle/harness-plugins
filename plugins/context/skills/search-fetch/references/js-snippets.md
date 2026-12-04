# servo-fetch 增强 JS 片段库

`--js` 语义边界(实测 + 上游源码佐证,写片段前必读):

- **同步单发**:表达式在 load + `--settle` 后求值一次,返回值直接转 JSON 输出
- **不 await Promise**:`new Promise(...)` 求值得 `{}`——片段必须是同步 IIFE
- **与 `--format` 互斥**:`--js` 与 `--format markdown` 等同现直接 CLI 报错;且 HTML 快照先于用户 JS 抓取,**改 DOM 不会进 Readability**
- **无文件注入旗标**:只有 `--js <EXPR>` 单表达式;要"文件级"体验用 bash 读入:`--js "$(< references/js/<片段>.js)"`
- 无 scroll/点击/waitForSelector(只读引擎,官方明言)

因此组合姿势只有一种:**单表达式 IIFE"清障 + 自提取"**,一段 JS 内完成"关墙、剥壳、提正文"并 JSON.stringify 返回。

片段以 `.js` 实文件存于 [js/](js/) 目录,agent 直接 `$(< )` 读入;下文代码块与文件同内容,便于按需改。

片段里的 `slice(0,N)` 控制回读长度(全文去掉 slice);调试期先小 N,验证后放开。

## 1. 正文自提取(--format markdown 空/废时)

文件:`js/extract-main.js`

```js
(function(){document.querySelectorAll('script,style,noscript,nav,footer,header,aside,iframe').forEach(e=>e.remove());var c=[...document.querySelectorAll('article,main,[role=main]')].sort((a,b)=>b.innerText.length-a.innerText.length)[0]||document.body;return JSON.stringify({title:document.title,len:c.innerText.length,text:c.innerText.slice(0,3000)})})()
```

等价 Readability(剥 script/style/导航 + 取最长正文容器),HN 实测 3764 字正文直出。`--selector` 失效(容器无语义标签)时同形兜底,换 querySelector 目标即可。

## 2. 懒加载整页(--viewport 大窗,IntersectionObserver 依赖)

```bash
servo-fetch "<URL>" --viewport 4096x4096 --format markdown --settle 5000
```

懒加载靠 IntersectionObserver 视口命中——视口拉到 4096² 等于"一次全滚到底",无需 scroll 能力。此条不是 `--js`,是配套姿势;图片流(瀑布)实测有效。

## 3. 关墙提取(登录弹窗/consent 遮罩盖住正文)

文件:`js/dismiss-walls.js`

```js

```js
(function(){['Modal-wrapper','SignFlow','login-modal','onetrust-consent-sdk','cookie-banner','paywall'].forEach(s=>document.querySelectorAll('.'+s).forEach(e=>e.remove()));document.querySelectorAll('[class*="overlay" i],[id*="overlay" i],[class*="modal" i],[aria-hidden="true"]').forEach(e=>e.remove());var c=[...document.querySelectorAll('article,main,[role=main]')].sort((a,b)=>b.innerText.length-a.innerText.length)[0]||document.body;return JSON.stringify({title:document.title,len:c.innerText.length,text:c.innerText.slice(0,3000)})})()
```

正文已渲染但被遮罩挡住 visibility 过滤的场景;class 名按目标站 grep HTML 后增补。

## 4. 诊断探针(先跑这条,再选上面的)

文件:`js/diagnose.js`

```js

```js
(function(){return JSON.stringify({url:location.href,title:document.title,bodyLen:document.body.innerText.length,bodyHead:document.body.innerText.slice(0,200)})})()
```

输出解读:

| 症状 | 判定 | 走法 |
|---|---|---|
| bodyLen>0 且 bodyHead 是正文 | Readability 挑容器失败 | 片段 1 自提取 |
| bodyLen 0 / title「请稍候…」/「Just a moment」 | **挑战页**(Cloudflare/zse-ck 反爬壳) | JS 无解,走表内降级道 |
| bodyHead 是登录/consent 墙文案 | 墙挡正文 | 片段 3 关墙 |
| 长页只有上半截 | 懒加载未触发 | 姿势 2 大视口 |

## 5. 会话接力(多步站点:先访问拿 cookie,再带 cookie 进)

```bash
servo-fetch "<入口URL>" --cookie-jar cookies.txt --format text -q
servo-fetch "<目标URL>" --cookies cookies.txt --format markdown
```

入口页(首页/文章列表)常无墙,cookie 拿到后目标页即放行;比 `--user-agent` 伪装更进一步。

## 6. 可见性过滤兜底(--visibility,正文被误剥时)

```bash
servo-fetch "<URL>" --visibility off --format markdown
```

三档:moderate(默认,剥 cookie 横幅/弹窗/CSS 隐藏)/ strict(再加 sr-only)/ **off**(关旗标式剥除——正文被误判为噪音时用它;语义隐藏如 `[hidden]` 仍生效)。

## 7. 结构化提取(--schema,列表/商品/评论类,零 LLM)

```bash
servo-fetch "<URL>" --schema schema.json
servo-fetch <u1> <u2> --schema schema.json   # 批量 → NDJSON
```

schema 文件形(base_selector 圈条目,fields 圈字段):

```json
{
  "base_selector": ".product",
  "fields": [
    { "name": "title", "selector": "h2", "type": "text" },
    { "name": "price", "selector": ".price", "type": "text" },
    { "name": "url", "selector": "a", "type": "attribute", "attribute": "href" }
  ]
}
```

type 五值:text / attribute / html / inner_html / nested_list;空 selector `""` 读条目自身(nested_list 内取每项自己的文本常用)。schema 载入时校验,选错报 EX_DATAERR(65)。比 `--js` 手写稳定:声明式、可复用、批量 NDJSON 直出。

## 8. 全站采集控界(crawl 高级过滤)

```bash
servo-fetch crawl "<起点>" --limit 50 --max-depth 3 \
  --include "/docs/**" --exclude "/docs/archive/**" \
  --concurrency 4 --delay-ms 500 --format json --output-dir out/
```

- `--include/--exclude` 路径 glob 控界;`--concurrency >1` 并行(完成序);`--delay-ms 500` 默认限速
- 退出码语义:部分页失败仍 0,**全失败才非 0**(批量 fetch 则任一失败即非 0)——脚本分支要知道
- 先 `map`(sitemap 发现,不渲染,快)圈 URL 清单,再批量 fetch,常优于盲 crawl

## 9. 退出码分支(脚本面,sysexits 约定)

| 码 | 义 | 脚本动作 |
|---|---|---|
| 0 | 成功(含 closed pipe) | 继续 |
| 2 / 64 | CLI 语法错 / 配置错 | 修命令,不重试 |
| 65 | schema 非法 | 修 schema |
| 66 | cookies 文件读不了 | 补文件 |
| 69 | SSRF 拦截(私有地址) | 换公网 URL |
| 70 | 引擎/处理失败 | 查 -v 日志 |
| **75** | **可重试超时/容量** | **唯一值得重试的码** |

## 难抓站判例表(实测 2026-12-04)

| 站 | 症状 | 根因 | 解 |
|---|---|---|---|
| news.ycombinator.com | 正文正常 | — | 基线对照站 |
| bing.com 搜索 | b_algo 提取正常 | — | 基线对照站 |
| webbtelescope.org/images | 默认视口 0 字节 | 懒加载(IntersectionObserver) | 姿势 2 大视口,实测 15k 字节 |
| zhihu.com | 挑战壳页(标语 1 行) | zse-ck 反爬挑战 JS | **JS 无解**;降级:换 mcp2cli 挂 search mcp / `ctxs` 已有记录 |
| openai.com | title「请稍候…」len=0 | Cloudflare 判流(servo 引擎指纹) | **JS 无解**;降级:同上,或 gh-mcp 搜缓存镜像 |
| 挑战页总判别 | 上述两症状 | 引擎被点名 | 不烧 settle 重试——直接走降级道并写明 |

其他上游明示边界:CAPTCHA 站不支持;PDF URL 按 Content-Type 自动检测直提(MCP 面确认,CLI 走 markdown 提取);`accessibility_tree` 格式 MCP 独有(CLI 无)。

## MCP 与 CLI 的面差(同一引擎的两个驱动入口)

| 能力 | CLI | MCP |
|---|---|---|
| 分页读长文 | 无(全文直出) | `maxLength`(默认 5000)+ `startIndex`,截断尾带 next 提示 |
| accessibility_tree | 无 | fetch/batch_fetch format 值 |
| 大响应上限 | stdout 无界 | 文本 1MB / 截图 base64 8MB,超限整块省略 + 省略数 |
| 会话接力 | `--cookie-jar` → `--cookies` 可链 | worker 一次性,不跨调用 |
| schema / 片段文件 | `--schema` / `--js $(<file)` | 无文件道(execute_js 只吃表达式串) |
| 批量上限 | 无硬限 | batch_fetch ≤ 20 URL / crawl ≤ 500 页 |
| 截图 | `--format png -o` 落文件 | screenshot 工具返回数据 |

冲突预警:CLI `--js` 与 `--format` 互斥(Clap 层);MCP 无此冲突(execute_js 独立工具)。

JS 无解的降级道(给 agent 的明示):skill 正文的降级链是第一道;仍不行→ search-fetch skill 边界节指的替代(gh-research 查同名文档镜像 / ctxs 查本地记录)。**降级使用时产出必须写明正道与原因**(仓纪律:自己的工具自己走)。
