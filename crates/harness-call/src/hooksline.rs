// HOOK 行:静态配置面(三源:全局/项目级/已启用插件)为底,运行时态叠加——
// 跑过的 hook 带 ✓✗+耗时(绿/红),没跑过的灰显(名字仍在,全貌可见)。
// 收敛形态:仅脚本名 + 状态符,事件/匹配器/来源前缀全略(行长恒稳)。
use crate::runlog;
use crate::services;
use crate::util::{home, read_json};
use serde_json::Value;
use std::path::PathBuf;

const DIM: &str = "\x1b[2m";
const R: &str = "\x1b[0m";

pub fn line(cwd: &str, session_id: &str) -> Option<String> {
    let names = configured_names(cwd);
    if names.is_empty() {
        return None;
    }
    let ran = runlog::last_by_name(session_id, cwd);
    let parts: Vec<String> = names
        .into_iter()
        .map(|name| match ran.get(&name) {
            Some(st) => {
                let (mark, color) = if st.ok {
                    ("✓", "\x1b[32m")
                } else {
                    ("✗", "\x1b[31m")
                };
                let dur = if st.ms >= 1000 {
                    format!("{}s", st.ms / 1000)
                } else {
                    format!("{}ms", st.ms)
                };
                format!("{color}{mark} {name} {dur}{R}")
            }
            None => format!("{DIM}\u{25CC} {name}{R}"),
        })
        .collect();
    Some(parts.join("  "))
}

fn configured_names(cwd: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |v: &Value| {
        let Some(hooks) = v.get("hooks").and_then(|h| h.as_object()) else { return };
        for groups in hooks.values() {
            let Some(groups) = groups.as_array() else { continue };
            for g in groups {
                let Some(cmds) = g.get("hooks").and_then(|h| h.as_array()) else { continue };
                for h in cmds {
                    if h.get("type").and_then(|t| t.as_str()) != Some("command") {
                        continue;
                    }
                    if let Some(cmd) = h.get("command").and_then(|c| c.as_str()) {
                        let n = hook_name(cmd);
                        if !n.is_empty() && !out.contains(&n) {
                            out.push(n);
                        }
                    }
                }
            }
        }
    };
    if let Some(v) = read_json(&home().join(".claude/settings.json")) {
        push(&v);
    }
    if !cwd.is_empty() {
        let base = PathBuf::from(cwd.replace('\\', "/")).join(".claude");
        for f in ["settings.json", "settings.local.json"] {
            if let Some(v) = read_json(&base.join(f)) {
                push(&v);
            }
        }
    }
    services::for_each_enabled(&mut |_name, _root, j| push(j));
    out.sort();
    out
}

// 尾 token 取名:hook.sh bash-fix → "bash-fix";老形态 bash-fix.sh → "bash-fix"
fn hook_name(cmd: &str) -> String {
    let last = cmd.split_whitespace().last().unwrap_or("");
    let last = last.trim_matches(['\'', '"']);
    let mut name = last.rsplit('/').next().unwrap_or(last);
    name = name.rsplit('\\').next().unwrap_or(name);
    name.trim_end_matches(".sh").to_string()
}
