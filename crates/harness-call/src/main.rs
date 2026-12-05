// harness-call:状态栏渲染器(2026-12-02 Rust 单二进制重写,bash/jq/node 管线退役)。
// 视觉与原 statusline.sh 逐字对齐:五行原样 + 新增第 6 行 HOOK(静态配置面)。
// spawn 治理:stdin JSON 一次解析(原 6 发 jq);MCP/LSP 自足重算单进程内
// (原 bash+6jq+1node);git 状态 5s/tag 1h TTL 缓存(原 6 发 git + 8 发 jq)。
use harness_call::{gitinfo, hookctl, hooksline, input, services, telemetry, util};
use std::fmt::Write as _;

// ── 调色板(与 bash 版逐色对齐)──
const R: &str = "\x1b[0m";
const C_MODEL: &str = "\x1b[36m";
const C_TIME: &str = "\x1b[37m";
const C_MCP: &str = "\x1b[35m";
const C_LSP: &str = "\x1b[33m";
const C_GIT: &str = "\x1b[34m";
const C_DIR: &str = "\x1b[37m";
const C_KEY: &str = "\x1b[2m";
const C_HOOK: &str = "\x1b[36m";
const C_OK: &str = "\x1b[32m";

fn main() {
    // 入口:statusLine 渲染(无参 stdin)/ hook 派发(`hook <name>`)/
    // evo 工具(trace/graph/lint)/ flow / release / help。
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("help") | Some("--help") | Some("-h") => {
            print!("{}", help_text());
            std::process::exit(0);
        }
        Some("version") | Some("--version") | Some("-V") => {
            println!("harness-call {}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }
        Some("hook") => {
            let name = args.get(1).cloned().unwrap_or_default();
            std::process::exit(hookctl::run(&name));
        }
        Some("flow") => {
            args.remove(0);
            let code = harness_call::flow::run(&args);
            std::process::exit(code);
        }
        Some("release") => {
            args.remove(0);
            let sp = telemetry::start("release").attr("args", &args.join(" "));
            let code = harness_call::release::run(&args);
            sp.attr("exit", &code.to_string()).finish();
            std::process::exit(code);
        }
        Some("trace") => {
            let sp = telemetry::start("trace")
                .attr("args", &args.join(" "));
            // evo trace 摊平:harness-call trace <session.jsonl> [--limit N]
            args.remove(0);
            let code = harness_call::evo::run_trace(&args);
            sp.attr("exit", &code.to_string()).finish();
            std::process::exit(code);
        }
        Some("graph") => {
            let sp = telemetry::start("graph")
                .attr("args", &args.join(" "));
            // evo graph 摊平:harness-call graph [health|deps <路径>]
            args.remove(0);
            let code = harness_call::evo::run_graph(&args);
            sp.attr("exit", &code.to_string()).finish();
            std::process::exit(code);
        }
        Some("lint") => {
            let sp = telemetry::start("lint")
                .attr("args", &args.join(" "));
            // evo lint 摊平:harness-call lint(五面把门)
            let code = harness_call::evo::run_lint();
            sp.attr("exit", &code.to_string()).finish();
            std::process::exit(code);
        }
        // 未知首参:提示而不是静默回退 statusline(人类敲 CLI 时防误导)
        Some(other) if !other.is_empty() && other != "--" => {
            eprintln!("harness-call: 未知命令 `{other}`\n");
            eprint!("{}", help_text());
            eprintln!("提示:statusline 渲染不需要参数(CC 经 stdin 传入);命令面见上表");
            std::process::exit(2);
        }
        _ => {}
    }

    let inp = input::read();

    let mut out = String::new();
    let sep = format!(" {C_KEY}│{R} ");

    // ── L1: Model │ Ctx │ Time ──
    let (c_ctx, c_bar_f) = ctx_colors(inp.ctx_pct);
    let bar = ctx_bar(inp.ctx_pct, c_bar_f);
    let line1 = format!(
        "{C_KEY}Model:{R} {C_MODEL}{model}{R}{sep}{C_KEY}Ctx:{R} {c_ctx}{bar}{R} {c_ctx}{used}/{total} {pct}%{R}{sep}{C_KEY}Time:{R} {C_TIME}{dur}{R}",
        model = inp.model,
        used = fmt_tokens(inp.ctx_used),
        total = fmt_tokens(inp.ctx_total),
        pct = inp.ctx_pct,
        dur = fmt_duration(inp.duration_ms)
    );
    let _ = writeln!(out, "{line1}");

    // ── L2/L3: MCP / LSP ──
    let svc = services::collect(&inp.session_id, &inp.cwd);
    if !svc.mcp.is_empty() {
        let _ = writeln!(out, "{C_KEY}MCP:{R} {C_MCP}{}{R}", util::join_dots(&svc.mcp));
    }
    if !svc.lsp.is_empty() {
        let _ = writeln!(out, "{C_KEY}LSP:{R} {C_LSP}{}{R}", util::join_dots(&svc.lsp));
    }

    // ── L4: Branch/Tag/Staged/Modified/Untracked │ Dir ──
    let cwd_disp = inp.cwd.replace('\\', "/");
    if let Some(g) = gitinfo::get(&inp.session_id, &inp.cwd) {
        let mut line4 = format!("{C_KEY}Branch:{R} {C_GIT}{}{R}", g.branch);
        if let Some(t) = &g.tag {
            line4 = format!("{line4}{sep}{C_KEY}Tag:{R} {C_GIT}{t}{R}");
        }
        for (key, v) in [
            ("Staged", g.staged),
            ("Modified", g.modified),
            ("Untracked", g.untracked),
        ] {
            if v > 0 {
                line4 = format!("{line4}{sep}{C_KEY}{key}:{R} {C_GIT}{v}{R}");
            }
        }
        if !cwd_disp.is_empty() {
            line4 = format!("{line4}{sep}");
        }
        if !cwd_disp.is_empty() {
            line4 = format!("{line4}{C_KEY}Dir:{R} {C_DIR}{cwd_disp}{R}");
        }
        let _ = writeln!(out, "{line4}");
    } else if !cwd_disp.is_empty() {
        let _ = writeln!(out, "{C_KEY}Dir:{R} {C_DIR}{cwd_disp}{R}");
    }

    // ── L5: Cron(保留原语义:cwd/.claude/scheduled_tasks.json)──
    cron_line(&inp.cwd, &mut out);

    // ── L6: HOOK(0.3.0 新增,静态配置面)──
    if let Some(h) = hooksline::line(&inp.cwd, &inp.session_id) {
        let _ = writeln!(out, "{C_KEY}HOOK:{R} {C_HOOK}{h}{R}");
    }

    print!("{out}");
    // 渲染 span 降采样:同会话 10 分钟一发(状态栏每几百毫秒渲染一次,
    // 全发会把 traces 流淹掉;采样窗走项目态哨兵文件 mtime)
    if let Some(sp) = sample_statusline_span(&inp.session_id, &inp.cwd) {
        sp.attr("model", &inp.model).finish();
    }
}

// None = 本窗口已发过,静默;Some(sp) = 该发
fn sample_statusline_span(session_id: &str, cwd: &str) -> Option<telemetry::Span> {
    let sentinel = harness_call::runlog::state_dir(cwd)?
        .join(format!("sl-span-{}.flag", session_id));
    let fresh = harness_call::util::file_age_secs(&sentinel)
        .map(|a| a < 600)
        .unwrap_or(false);
    if fresh {
        return None;
    }
    let _ = std::fs::write(&sentinel, b"1");
    Some(telemetry::start("statusline.render"))
}

// ── Context 面原语义照搬 ──

fn ctx_colors(pct: i64) -> (&'static str, &'static str) {
    if pct >= 80 {
        ("\x1b[31m", "\x1b[31m")
    } else if pct >= 60 {
        ("\x1b[33m", "\x1b[33m")
    } else {
        ("\x1b[32m", "\x1b[32m")
    }
}

fn ctx_bar(pct: i64, c_f: &'static str) -> String {
    let pct = pct.clamp(0, 100);
    let filled = (pct / 10) as usize;
    let mut s = String::new();
    let _ = write!(s, "{c_f}");
    for _ in 0..filled {
        s.push('▓');
    }
    let _ = write!(s, "{C_KEY}");
    for _ in 0..(10 - filled) {
        s.push('░');
    }
    let _ = write!(s, "{R}");
    s
}

fn fmt_tokens(n: i64) -> String {
    if n >= 1_000_000 {
        let m = n / 100_000;
        if m % 10 == 0 {
            format!("{}M", m / 10)
        } else {
            format!("{}.{}M", m / 10, m % 10)
        }
    } else if n >= 1_000 {
        format!("{}K", n / 1_000)
    } else {
        format!("{n}")
    }
}

fn fmt_duration(ms: i64) -> String {
    let s = ms / 1000;
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h}h{m}m{sec}s")
    } else if m > 0 {
        format!("{m}m{sec}s")
    } else if ms % 1000 >= 100 {
        format!("{sec}.{}s", ms % 1000 / 100)
    } else {
        format!("{sec}s")
    }
}

fn cron_line(cwd: &str, out: &mut String) {
    if cwd.is_empty() {
        return;
    }
    let f = std::path::Path::new(cwd).join(".claude/scheduled_tasks.json");
    let Some(j) = util::read_json(&f) else { return };
    let Some(tasks) = j.get("tasks").and_then(|t| t.as_array()) else { return };
    if tasks.is_empty() {
        return;
    }
    let mut parts = Vec::new();
    for t in tasks {
        let cron = t.get("cron").and_then(|c| c.as_str()).unwrap_or("?");
        let prompt = t.get("prompt").and_then(|p| p.as_str()).unwrap_or("");
        let recurring = t.get("recurring").and_then(|r| r.as_bool()).unwrap_or(false);
        let tag = if recurring { "↻" } else { "①" };
        let p = if prompt.chars().count() > 30 {
            let truncated: String = prompt.chars().take(27).collect();
            format!("{truncated}...")
        } else {
            prompt.to_string()
        };
        let mut part = format!("{C_MCP}{tag} {cron}{R}");
        if !p.is_empty() {
            part = format!("{part} {C_TIME}\"{p}\"{R}");
        }
        parts.push(part);
    }
    let body = parts.join(&format!(" {C_KEY}· {R}"));
    let _ = writeln!(out, "{C_KEY}Cron:{R} {C_OK}{}{R} {body}", tasks.len());
}

// CLI 帮助面:摊平命令清单(hook 子命令名与 hooksline 静态注册面对齐)
fn help_text() -> String {
    let mut s = String::new();
    s.push_str("harness-call — statusline 渲染 + hook 派发 + evo 工具(单二进制)\n\n");
    s.push_str("用法: harness-call <命令> [参数]\n\n");
    s.push_str("命令:\n");
    s.push_str("  (无参)              statusline 渲染(CC 经 stdin 传 JSON,人类不直接用)\n");
    s.push_str("  hook <name>         hook 派发:bash-fix | tool-hint-fail | tool-hint-post |\n");
    s.push_str("                        md-guard | comment-hint | flow-guard | runtime-detect\n");
    s.push_str("  trace <file.jsonl>  意图轨迹(CCSI/OSC 剥离,四组数 + 文件意图时间线)\n");
    s.push_str("                        [--limit N]\n");
    s.push_str("  graph [health|deps <路径>]\n");
    s.push_str("                      事实源→派生物边表;STALE 检查\n");
    s.push_str("  lint                五面把门:skills/memory/evo/relations/alint\n");
    s.push_str("  flow <start <name>|next|done <run> <节点> [note]|fail|status>\n");
    s.push_str("                      DAG 流程控制(模板在项目 .claude/evo.json)\n");
    s.push_str("  release <plugin> <ver> [note]\n");
    s.push_str("                      插件版本 bump 三面同步(plugin.json/README/CHANGELOG)\n");
    s.push_str("  version | help\n\n");
    s.push_str("遥测:HC_TELEMETRY=off 关(缺省开);端点 HC_OTEL_ENDPOINT 覆盖。\n");
    s
}
