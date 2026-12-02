// HOOK 行(0.3.0 新增):静态配置面——扫全局 ~/.claude/settings.json、
// 项目 .claude/settings.json + settings.local.json、已启用插件 plugin.json
// 三源的 hooks 注册,展示 事件(匹配器) 脚本名。零运行时开销、零注册迁移。
use crate::services;
use crate::util::{home, read_json};
use serde_json::Value;
use std::path::PathBuf;

pub fn line(cwd: &str) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(v) = read_json(&home().join(".claude/settings.json")) {
        push(&v, "G", &mut parts);
    }
    if !cwd.is_empty() {
        let base = PathBuf::from(cwd.replace('\\', "/")).join(".claude");
        for f in ["settings.json", "settings.local.json"] {
            if let Some(v) = read_json(&base.join(f)) {
                push(&v, "P", &mut parts);
            }
        }
    }
    services::for_each_enabled(&mut |name, _root, j| {
        push(j, name, &mut parts);
    });
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" · "))
    }
}

fn push(v: &Value, src: &str, out: &mut Vec<String>) {
    let Some(hooks) = v.get("hooks").and_then(|h| h.as_object()) else {
        return;
    };
    for (event, groups) in hooks {
        let Some(groups) = groups.as_array() else { continue };
        for g in groups {
            let matcher = g.get("matcher").and_then(|m| m.as_str()).unwrap_or("");
            let Some(cmds) = g.get("hooks").and_then(|h| h.as_array()) else { continue };
            for h in cmds {
                if h.get("type").and_then(|t| t.as_str()) != Some("command") {
                    continue;
                }
                let cmd = h.get("command").and_then(|c| c.as_str()).unwrap_or("");
                if cmd.is_empty() {
                    continue;
                }
                let ev = if matcher.is_empty() {
                    event.clone()
                } else {
                    format!("{event}({matcher})")
                };
                let entry = format!("{src}:{ev} {}", hook_name(cmd));
                if !out.contains(&entry) {
                    out.push(entry);
                }
            }
        }
    }
}

// "bash ${CLAUDE_PLUGIN_ROOT}/scripts/bash-fix.sh" → "bash-fix.sh"
fn hook_name(cmd: &str) -> String {
    let last = cmd.split_whitespace().last().unwrap_or(cmd);
    let last = last.trim_matches(['\'', '"']);
    let last = last.rsplit('/').next().unwrap_or(last);
    last.rsplit('\\').next().unwrap_or(last).to_string()
}
