// statusline 渲染:stdin JSON(CC 传入)→ 六行状态。
// L1 Model/Ctx/Time │ L2 Git │ L3 MCP │ L4 Goal │ L5 Cron │ L6 SKILL │ L7 HOOK
use crate::gitinfo;
use crate::util;
use serde_json::Value;
use std::fmt::Write as _;

const R: &str = "\x1b[0m";
const C_MODEL: &str = "\x1b[36m";
const C_TIME: &str = "\x1b[37m";
const C_MCP: &str = "[35m";
const C_GIT: &str = "\x1b[34m";
const C_DIR: &str = "\x1b[37m";
const C_KEY: &str = "\x1b[2m";
const C_HOOK: &str = "\x1b[36m";
const C_OK: &str = "\x1b[32m";

pub fn render() {
    let Some(raw) = util::read_stdin() else {
        return;
    };
    if std::env::var("HC_DEBUG").ok().as_deref() == Some("1") {
        let cwd = std::env::var("CLAUDE_PROJECT_DIR")
            .or_else(|_| std::env::var("PWD"))
            .unwrap_or_default();
        if let Some(root) = crate::util::project_root(&cwd) {
            let dir = root.join(".claude/state");
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join("statusline-payload.json"), &raw);
        }
    }
    let Ok(j) = serde_json::from_str::<Value>(&raw) else {
        return;
    };
    let model = j
        .get("model")
        .and_then(|m| m.get("display_name"))
        .and_then(|n| n.as_str())
        .unwrap_or("").to_string();
    let cwd = j.get("workspace").and_then(|w| w.get("current_dir")).and_then(|c| c.as_str()).unwrap_or("").to_string();
    let transcript = j.get("transcript_path").and_then(|t| t.as_str()).unwrap_or("").to_string();
    let session_id = j.get("session_id").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let duration_ms = j
        .get("cost")
        .and_then(|c| c.get("total_duration_ms"))
        .and_then(|d| d.as_i64())
        .unwrap_or(0);
    let cw = j.get("context_window").cloned().unwrap_or(serde_json::json!({}));
    let ctx_pct = cw.get("used_percentage").and_then(|p| p.as_f64()).unwrap_or(0.0);
    let ctx_used = cw
        .get("current_usage")
        .and_then(|u| u.get("input_tokens"))
        .and_then(|t| t.as_i64())
        .unwrap_or(0);
    let ctx_total = cw.get("context_window_size").and_then(|t| t.as_i64()).unwrap_or(0);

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


    // ── L2: Branch/Push/Pull/Tag/Staged/Modified/Untracked │ Dir ──
    let cwd_disp = cwd.replace('\\', "/");
    if let Some(g) = gitinfo::get(&cwd) {
        let mut line2 = format!("{C_KEY}Branch:{R} {C_GIT}{}{R}", g.branch);
        // 远端差集:↑ahead ↓behind(本地 tracking 数据,非实时 fetch)
        if let Some(n) = g.ahead {
            line2 = format!("{line2}{sep}{C_KEY}Push:{R} {C_GIT}↑{n}{R}");
        }
        if let Some(n) = g.behind {
            line2 = format!("{line2}{sep}{C_KEY}Pull:{R} {C_GIT}↓{n}{R}");
        }
        if let Some(t) = &g.tag {
            line2 = format!("{line2}{sep}{C_KEY}Tag:{R} {C_GIT}{t}{R}");
        }
        for (key, v) in [("Staged", g.staged), ("Modified", g.modified), ("Untracked", g.untracked)] {
            if v > 0 {
                line2 = format!("{line2}{sep}{C_KEY}{key}:{R} {C_GIT}{v}{R}");
            }
        }
        if !cwd_disp.is_empty() {
            line2 = format!("{line2}{sep}{C_KEY}Dir:{R} {C_DIR}{cwd_disp}{R}");
        }
        let _ = writeln!(out, "{line2}");
    } else if !cwd_disp.is_empty() {
        let _ = writeln!(out, "{C_KEY}Dir:{R} {C_DIR}{cwd_disp}{R}");
    }

    // ── L3: MCP(三源推导:全局/项目 settings mcpServers + 已启用插件 .mcp.json)──
    if let Some(mcp) = mcp_names() {
        let _ = writeln!(out, "{C_KEY}MCP:{R} {C_MCP}{}{R}", mcp.join(" · "));
    }

    // ── L4: Goal(会话任务面:~/.claude/tasks/<session_id>/ 落盘)──
    if let Some(goal) = goal_line(&session_id) {
        let _ = writeln!(out, "{C_KEY}Goal:{R} {C_OK}{goal}{R}");
    }

    // ── L5: Cron/Loop ──
    cron_line(&cwd, &mut out);

    // ── SKILL 行:本会话用过的 skill(转录 tool_use 扫描,去重)
    if let Some(sk) = skill_line(&transcript) {
        let _ = writeln!(out, "{C_KEY}SKILL:{R} {C_MODEL}{}{R}", sk.join(" · "));
    }

    // ── L6: HOOK(静态注册面:已启用插件 manifest 的 hooks 键)──
    if let Some(h) = hook_line(&cwd) {
        let _ = writeln!(out, "{C_KEY}HOOK:{R} {C_HOOK}{h}{R}");
    }

    print!("{out}");
}

fn ctx_colors(pct: f64) -> (&'static str, &'static str) {
    if pct >= 80.0 {
        ("\x1b[31m", "\x1b[31m")
    } else if pct >= 60.0 {
        ("\x1b[33m", "\x1b[33m")
    } else {
        ("\x1b[32m", "\x1b[32m")
    }
}

fn ctx_bar(pct: f64, c_f: &'static str) -> String {
    let pct = pct.clamp(0.0, 100.0);
    let filled = (pct / 10.0) as usize;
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

// Cron/Loop 行:durable cron 读项目 .claude/scheduled_tasks.json(tasks: id/cron/prompt/recurring),
// loop 模式探测项目 .claude/loop.md(/loop 定时任务文件,存在即显示)。
fn cron_line(cwd: &str, out: &mut String) {
    if cwd.is_empty() {
        return;
    }
    let mut parts = Vec::new();
    let f = std::path::Path::new(cwd).join(".claude/scheduled_tasks.json");
    if let Ok(text) = std::fs::read_to_string(&f) {
        if let Ok(j) = serde_json::from_str::<Value>(&text) {
            if let Some(tasks) = j.get("tasks").and_then(|t| t.as_array()) {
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
                    let mut part = format!("{C_OK}{tag} {cron}{R}");
                    if !p.is_empty() {
                        part = format!("{part} {C_TIME}\"{p}\"{R}");
                    }
                    parts.push(part);
                }
            }
        }
    }
    if std::path::Path::new(cwd).join(".claude/loop.md").exists() {
        parts.push(format!("{C_OK}↻ loop.md{R}"));
    }
    if parts.is_empty() {
        return;
    }
    let body = parts.join(&format!(" {C_KEY}· {R}"));
    let _ = writeln!(out, "{C_KEY}Cron:{R} {body}");
}

// Goal 行:会话任务进度。载荷带 session_id,直读 ~/.claude/tasks/<session_id>/<n>.json
// (TaskCreate 落盘面:id/subject/status),计数 completed/in_progress 并显示首个未完成任务。
fn goal_line(session_id: &str) -> Option<String> {
    if session_id.is_empty() {
        return None;
    }
    let dir = util::home().join(".claude/tasks").join(session_id);
    let files = std::fs::read_dir(&dir).ok()?;
    let mut done = 0;
    let mut active: Vec<String> = Vec::new();
    let mut total = 0;
    for f in files.flatten() {
        let Ok(text) = std::fs::read_to_string(f.path()) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
        if v.get("subject").is_none() {
            continue;
        }
        total += 1;
        match v.get("status").and_then(|s| s.as_str()) {
            Some("completed") => done += 1,
            Some(s) if s != "cancelled" => {
                let subject = v
                    .get("subject")
                    .or_else(|| v.get("activeForm"))
                    .and_then(|s| s.as_str())
                    .unwrap_or("");
                active.push(subject.to_string());
            }
            _ => {}
        }
    }
    if total == 0 {
        return None;
    }
    let mut line = format!("{C_GIT}☑ {done}/{total}{R}");
    if let Some(first) = active.first() {
        let t: String = first.chars().take(40).collect();
        let ell = if first.chars().count() > 40 { "…" } else { "" };
        line = format!("{line} {C_TIME}❯ {t}{ell}{R}");
    }
    Some(line)
}

// SKILL 行:读会话转录 JSONL,扫 assistant 消息里 name=="Skill" 的 tool_use,
// 取 input.skill 去重(保序)。转录大时只扫尾部:skill 用过即留,尾部近千行足够覆盖;
// 读不到/解析失败静默跳过(行不显示)。
// 带插件前缀的 skill(plugin:skill 形)只显示当前仍存在的——插件已卸载或
// skill 已并入/改名的不显示(SKILL 行是工作面,不是历史档案)。
fn skill_line(transcript: &str) -> Option<Vec<String>> {
    if transcript.is_empty() {
        return None;
    }
    let Ok(text) = std::fs::read_to_string(transcript) else {
        return None;
    };
    let live = live_skills();
    let mut seen: Vec<String> = Vec::new();
    for line in text.lines().rev() {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let Some(content) = v
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_array())
        else {
            continue;
        };
        for block in content {
            if block.get("name").and_then(|n| n.as_str()) != Some("Skill") {
                continue;
            }
            if let Some(sk) = block
                .get("input")
                .and_then(|i| i.get("skill"))
                .and_then(|s| s.as_str())
            {
                // 插件前缀形:skill 必须当前仍存在;显示名去掉前缀(skill 名本就唯一)
                let mut ks = sk.to_string();
                if let Some((_plugin, bare)) = sk.split_once(':') {
                    if !live.contains(&sk.to_string()) {
                        continue;
                    }
                    ks = bare.to_string();
                }
                if !seen.contains(&ks) {
                    seen.push(ks);
                }
            }
        }
    }
    if seen.is_empty() {
        None
    } else {
        seen.reverse(); // 转录时间序
        Some(seen)
    }
}

// 当前存在的 plugin:skill 全名集合(装插件的 skills/ 目录扫描)。
fn live_skills() -> Vec<String> {
    let mut out = Vec::new();
    for (_name, install) in crate::util::installed_plugins() {
        let skills_dir = install.join("skills");
        let Ok(entries) = std::fs::read_dir(&skills_dir) else {
            continue;
        };
        for e in entries.flatten() {
            if e.path().join("SKILL.md").exists() {
                if let Some(dir) = e.file_name().to_str() {
                    out.push(format!("{_name}:{dir}"));
                }
            }
        }
    }
    out
}

// MCP 行:全局/项目 settings 的 mcpServers 键 + 已启用插件的 .mcp.json 键(去重)。
fn mcp_names() -> Option<Vec<String>> {
    let mut names: Vec<String> = Vec::new();
    let mut push_obj = |v: &Value| {
        if let Some(obj) = v.get("mcpServers").and_then(|m| m.as_object()) {
            for k in obj.keys() {
                let ks = k.to_string();
                if !names.contains(&ks) {
                    names.push(ks);
                }
            }
        }
    };
    for f in [
        util::home().join(".claude/settings.json"),
        std::path::PathBuf::from(".claude/settings.json"),
        std::path::PathBuf::from(".claude/settings.local.json"),
    ] {
        if let Ok(text) = std::fs::read_to_string(&f) {
            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                push_obj(&v);
            }
        }
    }
    if let Ok(text) = std::fs::read_to_string(util::home().join(".claude/plugins/installed_plugins.json")) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            if let Some(entries) = v.get("plugins").and_then(|p| p.as_object()) {
                for arr in entries.values() {
                    if let Some(first) = arr.as_array().and_then(|a| a.first()) {
                        let path = first.get("installPath").and_then(|p| p.as_str()).unwrap_or("");
                        let mj = std::path::Path::new(path).join(".mcp.json");
                        if let Ok(t) = std::fs::read_to_string(&mj) {
                            if let Ok(m) = serde_json::from_str::<Value>(&t) {
                                push_obj(&m);
                            }
                        }
                        let pj = std::path::Path::new(path).join(".claude-plugin/plugin.json");
                        if let Ok(t) = std::fs::read_to_string(&pj) {
                            if let Ok(m) = serde_json::from_str::<Value>(&t) {
                                push_obj(&m);
                            }
                        }
                    }
                }
            }
        }
    }
    if names.is_empty() { None } else { names.sort(); Some(names) }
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
        Some(names.join(" · "))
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
