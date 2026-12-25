// statusline 渲染:stdin JSON(CC 传入)→ 六行状态。
// L1 Model/Ctx/Time │ L2 MCP │ L3 LSP │ L4 Git │ L5 Cron │ L6 HOOK
use crate::gitinfo;
use crate::util;
use serde_json::Value;
use std::fmt::Write as _;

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

pub fn render() {
    let Some(raw) = util::read_stdin() else {
        return;
    };
    let Ok(j) = serde_json::from_str::<Value>(&raw) else {
        return;
    };
    let model = j.get("model").and_then(|m| m.as_str()).unwrap_or("").to_string();
    let cwd = j.get("workspace").and_then(|w| w.get("current_dir")).and_then(|c| c.as_str()).unwrap_or("").to_string();
    let duration_ms = j.get("duration_ms").and_then(|d| d.as_i64()).unwrap_or(0);
    let ctx_pct = j
        .get("context")
        .and_then(|c| c.get("used_percentage"))
        .and_then(|p| p.as_i64())
        .unwrap_or(0);
    let ctx_used = j.get("context").and_then(|c| c.get("used_tokens")).and_then(|t| t.as_i64()).unwrap_or(0);
    let ctx_total = j.get("context").and_then(|c| c.get("total_tokens")).and_then(|t| t.as_i64()).unwrap_or(0);

    let mut out = String::new();
    let sep = format!(" {C_KEY}│{R} ");

    // ── L1: Model │ Ctx │ Time ──
    let (c_ctx, c_bar_f) = ctx_colors(ctx_pct);
    let bar = ctx_bar(ctx_pct, c_bar_f);
    let line1 = format!(
        "{C_KEY}Model:{R} {C_MODEL}{model}{R}{sep}{C_KEY}Ctx:{R} {c_ctx}{bar}{R} {c_ctx}{used}/{total} {pct}%{R}{sep}{C_KEY}Time:{R} {C_TIME}{dur}{R}",
        used = fmt_tokens(ctx_used),
        total = fmt_tokens(ctx_total),
        pct = ctx_pct,
        dur = fmt_duration(duration_ms)
    );
    let _ = writeln!(out, "{line1}");

    // ── L2/L3: MCP / LSP(从 session 的 mcp_servers/lsp_servers 字段)──
    if let Some(mcp) = server_names(&j, "mcp_servers") {
        let _ = writeln!(out, "{C_KEY}MCP:{R} {C_MCP}{}{R}", mcp.join("·"));
    }
    if let Some(lsp) = server_names(&j, "lsp_servers") {
        let _ = writeln!(out, "{C_KEY}LSP:{R} {C_LSP}{}{R}", lsp.join("·"));
    }

    // ── L4: Branch/Tag/Staged/Modified/Untracked │ Dir ──
    let cwd_disp = cwd.replace('\\', "/");
    if let Some(g) = gitinfo::get(&cwd) {
        let mut line4 = format!("{C_KEY}Branch:{R} {C_GIT}{}{R}", g.branch);
        if let Some(t) = &g.tag {
            line4 = format!("{line4}{sep}{C_KEY}Tag:{R} {C_GIT}{t}{R}");
        }
        for (key, v) in [("Staged", g.staged), ("Modified", g.modified), ("Untracked", g.untracked)] {
            if v > 0 {
                line4 = format!("{line4}{sep}{C_KEY}{key}:{R} {C_GIT}{v}{R}");
            }
        }
        if !cwd_disp.is_empty() {
            line4 = format!("{line4}{sep}{C_KEY}Dir:{R} {C_DIR}{cwd_disp}{R}");
        }
        let _ = writeln!(out, "{line4}");
    } else if !cwd_disp.is_empty() {
        let _ = writeln!(out, "{C_KEY}Dir:{R} {C_DIR}{cwd_disp}{R}");
    }

    // ── L5: Cron ──
    cron_line(&cwd, &mut out);

    // ── L6: HOOK(静态注册面:已启用插件 manifest 的 hooks 键)──
    if let Some(h) = hook_line(&cwd) {
        let _ = writeln!(out, "{C_KEY}HOOK:{R} {C_HOOK}{h}{R}");
    }

    print!("{out}");
}

fn server_names(j: &Value, key: &str) -> Option<Vec<String>> {
    let arr = j.get(key).and_then(|v| v.as_array())?;
    let names: Vec<String> = arr
        .iter()
        .filter_map(|s| s.get("name").and_then(|n| n.as_str()).map(String::from))
        .collect();
    if names.is_empty() {
        None
    } else {
        Some(names)
    }
}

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
    let Ok(text) = std::fs::read_to_string(&f) else { return };
    let Ok(j) = serde_json::from_str::<Value>(&text) else { return };
    let Some(tasks) = j.get("tasks").and_then(|t| t.as_array()) else { return };
    if tasks.is_empty() {
        return;
    }
    let mut parts = Vec::new();
    for t in tasks {
        let cron = t.get("cron").and_then(|c| c.as_str()).unwrap_or("?");
        let prompt = t.get("prompt").and_then(|p| p.as_str()).unwrap_or("");
        let recurring = t.get("recurring").and_then(|r| r.as_bool()).unwrap_or(false);
        let tag = if recurring { "↻" } else { "○" };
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

// HOOK 行:静态清单(全局/项目级 settings + 已启用插件 manifest),按事件×matcher 组收敛只显组内第一个。
fn hook_line(cwd: &str) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    let mut seen: Vec<(String, String)> = Vec::new();
    let mut push = |v: &Value| {
        let Some(hooks) = v.get("hooks").and_then(|h| h.as_object()) else { return };
        for (event, groups) in hooks {
            let Some(groups) = groups.as_array() else { continue };
            for g in groups {
                let matcher = g.get("matcher").and_then(|m| m.as_str()).unwrap_or("").to_string();
                let Some(cmds) = g.get("hooks").and_then(|h| h.as_array()) else { continue };
                for h in cmds {
                    if h.get("type").and_then(|t| t.as_str()) != Some("command") {
                        continue;
                    }
                    if let Some(cmd) = h.get("command").and_then(|c| c.as_str()) {
                        let key = (event.clone(), matcher.clone());
                        if seen.contains(&key) {
                            continue;
                        }
                        let n = hook_name(cmd);
                        if !n.is_empty() && !names.contains(&n) {
                            names.push(n);
                            seen.push(key);
                        }
                    }
                }
            }
        }
    };
    if let Ok(text) = std::fs::read_to_string(util::home().join(".claude/settings.json")) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            push(&v);
        }
    }
    if !cwd.is_empty() {
        let base = std::path::PathBuf::from(cwd.replace('\\', "/")).join(".claude");
        for f in ["settings.json", "settings.local.json"] {
            if let Ok(text) = std::fs::read_to_string(base.join(f)) {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    push(&v);
                }
            }
        }
    }
    // 已启用插件 manifest:installed_plugins.json → 各插件 plugin.json hooks
    let ip = util::home().join(".claude/plugins/installed_plugins.json");
    if let Ok(text) = std::fs::read_to_string(&ip) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            if let Some(entries) = v.get("plugins").and_then(|p| p.as_object()) {
                for (_k, arr) in entries {
                    if let Some(first) = arr.as_array().and_then(|a| a.first()) {
                        let path = first.get("installPath").and_then(|p| p.as_str()).unwrap_or("");
                        let pj = std::path::Path::new(path).join(".claude-plugin/plugin.json");
                        if let Ok(t) = std::fs::read_to_string(&pj) {
                            if let Ok(m) = serde_json::from_str::<Value>(&t) {
                                push(&m);
                            }
                        }
                    }
                }
            }
        }
    }
    if names.is_empty() {
        None
    } else {
        names.sort();
        Some(names.join("  "))
    }
}

// 尾 token 取名:hook.sh bash-fix → "bash-fix"
fn hook_name(cmd: &str) -> String {
    let last = cmd.split_whitespace().last().unwrap_or("");
    let last = last.trim_matches(['\'', '"']);
    let mut name = last.rsplit('/').next().unwrap_or(last);
    name = name.rsplit('\\').next().unwrap_or(name);
    name.trim_end_matches(".sh").to_string()
}
