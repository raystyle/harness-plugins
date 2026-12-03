---
name: uv-tool
description: Create and run single-file Python tools with uv inline script metadata (PEP 723). Initialize a script with a Python version, add functional libraries to its inline dependency block, run it with an auto-managed ephemeral environment, and keep the script self-contained and portable. Use when the user says 建个单文件脚本工具、用 uv 写个小工具、单脚本加依赖、uv script、PEP 723、给脚本配 pydantic/polars、one-off script, or wants a quick Python utility without setting up a project. Not for multi-file projects (uv init project), installed CLI tools (uv tool install), or Python interpreter management (runtime skill).
---

# uv-tool — uv 单文件脚本工具(PEP 723 inline metadata)

一个 .py 文件自带依赖声明与 Python 版本,`uv run` 自动按需建环境——零 venv 手管、零 requirements 文件、拷给任何人(装了 uv)就能跑。

## 快捷道(三步)

```bash
uv init --script demo.py --python 3.12   # 建:头带 # /// script 元数据块
uv add --script demo.py 'pydantic' 'rich'  # 加依赖:写入块内 TOML(自动带 >= 下界)
uv run demo.py                           # 跑:环境按需创建并缓存,二跑 40ms 级
```

元数据块形(头部注释,`uv add` 维护,不手编):

```python
# /// script
# requires-python = ">=3.12"
# dependencies = [
#     "pydantic>=2.14.4",
#     "rich>=15.0.0",
# ]
# ///
```

## 库配伍表(功能域 → 顶库)

| 功能域 | 库 | 选它理由 |
|---|---|---|
| 标库优先 | argparse / pathlib / tomllib / json / sqlite3 / statistics | 单脚本多数场景零依赖即解(本地判例:11/12 脚本纯标库) |
| 数据校验 | `pydantic` | 类型即校验,外部数据入口必配 |
| 表格数据 | `polars` | Rust 引擎,大数据集比 pandas 快且 API 现代化;小数据/Excel 配 pandas+openpyxl |
| 终端输出 | `rich` | 颜色/表格/进度条一体;CLI 框架配 `typer`(自带 rich) |
| HTTP | `httpx` | 同步+异步一体、类型注解齐;极简一次性用 `requests` |
| 网页抽取 | `httpx` + `beautifulsoup4`(解析配 `lxml`) | 标准配伍 |
| 配置/序列化 | `pyyaml` / `orjson` | YAML 配置、极速 JSON |
| 临时一次性依赖 | `uv run --with <pkg> demo.py` | 不写进块,当次生效 |

## 坑门(七条,实现前逐条对照)

1. **项目目录里脚本依赖被忽略**:有 PEP 723 块时 `uv run` 只认块内 deps(官方语义);反向逃逸(无块脚本不想继承项目依赖)加 `--no-project`(放脚本名前)
2. **镜像烤进脚本**:`uv add --script` 会把本机配置的 index 写成块内 `[[tool.uv.index]]`(如 TUNA);内部分发无碍,对外共享时删该段
3. **无锁漂移**:块内默认 `>=` 下界;复现敏感场景 `uv add --script --bounds exact` 或 `uv lock --script demo.py`(锁形 `demo.py.lock`)
4. **脚本环境缓存不失效**:`--reinstall/--refresh` 对脚本环境无效(uv #15156);改块内依赖触发重解析,或清 UV_CACHE_DIR
5. **激活 venv 时加依赖会告警**:#15956 脚本环境独立于活动 venv,属预期——告警可无视,不要往 venv 装脚本依赖
6. **依赖膨胀**:能标库不三方;`--with` 试跑验证必要性后再落块
7. **重库首载慢**:polars 级别首载几十 MB(缓存后 41ms);高频小工具用标库形

## 分发与运行形

- **便携运行**:`#!/usr/bin/env -S uv run --script` shebang(Unix 可执行直跑;Windows 环境一律 `uv run <file>`)
- **stdin 管道**:`uv run - <<EOF` 或 `cat x | uv run -`(流式处理)
- **固化版本**:`uv lock --script` + 提交 `.lock`(团队复现)
- 边界:多文件/复杂配置/依赖组 → 升级为项目(`uv init` + pyproject.toml);常驻 CLI 工具 → `uv tool install`

## 边界

- 本 skill 只管 script 面;项目面/工具安装面归 uv 官方项目文档与 runtime skill
- uv 本体安装与镜像配置已在 dev 插件 runtime skill + bootstrap 脚本覆盖,不重复
