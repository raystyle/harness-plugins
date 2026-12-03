---
name: gh-research
description: GitHub precedent-research workflow using gh-mcp's read-only tools. Search public repositories, code, commits, issues and pull requests to find how the industry implemented a similar need, read the findings (files, issues, PRs), and build a queryable knowledge graph of one repository for architecture-level questions. Use when the user asks for precedent research, comparable projects, reference implementations, how others solved X, or test-suite analysis of an existing project. Not for writing to GitHub (all tools are read-only) or for reading one known file (call get_file_contents directly).
license: MIT
---

# gh-research: GitHub precedent research with gh-mcp

## Overview

gh-mcp is a read-only MCP server for public GitHub data. This skill turns its eleven tools into a research workflow: locate (search), understand (read), and analyze (graph). Results are always public repositories; output is compact markdown sized for a model context.

## Workflow

### Phase 1 — Locate with search tools

Pick the search tool by what the precedent lives in:

| Tool | Finds | Example query |
|---|---|---|
| `search_repositories` | candidate projects | `mcp server language:python stars:>500` |
| `search_code` | concrete implementations | `StreamableHTTPSessionManager repo:modelcontextprotocol/python-sdk` |
| `search_commits` | how a change landed | `add windows support repo:golang/go` |
| `search_issues` / `search_pull_requests` | discussions and trade-offs | `memory leak repo:python/cpython state:open` |

Queries take GitHub search qualifiers (`repo:`, `language:`, `stars:>N`, `topic:`, `label:`, `state:`); `is:public` is added automatically. Default page is 20 results; pass `page` to continue and `sort` (e.g. `stars`, `reactions`) to change ranking.

### Phase 2 — Understand with read tools

- `get_file_contents(owner, repo, path, ref, recursive, start_line, end_line)` — a file's lines (400 per window; continue with the returned `start_line`), a directory listing, or with `recursive: true` a subtree (400 entries; narrow with `path` when told to).
- `get_issue(owner, repo, issue_number)` / `get_pull_request(..., pull_number)` — one issue or PR with its description (first 100 lines) and the URL for the rest.

Standard loop: search to hit, read to verify, quote `repo:owner/name` back into the next search to narrow.

### Phase 3 — Analyze with graph tools (one repository, deep)

For "how is this codebase organized" questions:

1. `graph_build(owner, repo)` — clones (shallow, public repos only) and parses the code into a knowledge graph; returns a handle such as `graph_a3f9x2mq`. Building again is opt-in via `rebuild: true`; an existing graph is returned as-is.
2. `graph_query(handle, question, budget, depth)` — ask in plain language ("how does auth connect to storage"); the answer is a subgraph with file and line references. If truncated, the message states the budget needed to see everything — raise `budget` or lower `depth`, or ask about a more specific symbol.
3. `graph_list` — recall handles built earlier.

Graph tools need the server installed with the `[graph]` extra and `git`; if missing, the tool error names the install command.

## Test-suite analysis (frequent request)

1. `get_file_contents` with `recursive: true` on `tests` (or `test`/`spec`) to see the layout.
2. `search_code` with `path:tests language:<lang> <concept under test>` to find how a behaviour is covered.
3. `search_issues repo:<o>/<r> "test coverage"` for strategy discussions; `get_file_contents` on `conftest.py`/fixtures for the harness design.
4. For a structural view, `graph_build` then ask how tests relate to the code they cover.

## Errors are guidance

Every tool error states the cause and the next step:

- "needs a GitHub token" — the server lacks a token for code search; repository search still works.
- "not a public repository" — by design; private repositories are never served.
- "No graph is registered under handle" — the handle is unknown; call `graph_list` or rebuild.
- Rate-limit errors state how long to wait; retry after the wait, narrow the query, or continue on another tool.

## Precedent scope: three research lanes

先例研究不只有 GitHub 一条道。按先例所在处选道,可并行:

| 道 | 适用先例 | 工具 |
|---|---|---|
| **GitHub 道**(本 skill) | 代码实现、架构组织、踩坑史、演进线 | gh-mcp 十一工具(上面全套) |
| **Web 道**(search-fetch skill,本插件) | 文档站、行业文章、博客实践、非代码方案讨论、产品行为判例 | servo-fetch:Bing 搜索(JS ETL 提链接)→ 网页正文(Readability Markdown) |
| **本机实证道** | 上游安装包行为、CLI 输出格式、真实版本号(先例研究要"实测的负先例"时) | hc exec --on <machine> 实跑上游命令 |

选道判据:先例是**代码**走 GitHub 道;是**文档/讨论/行业实践**走 Web 道;是**运行行为/版本事实**走本机实证道。深度分析(adr skill 的 2-B 三线:坑史/演进/图分析)以 GitHub 道为主干,Web 道补文档面,实证道补行为面。

## Reference

Parameter tables, qualifier cheat-sheet, worked research patterns: `reference.md` in this skill folder.
