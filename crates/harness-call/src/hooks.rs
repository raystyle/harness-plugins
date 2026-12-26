// hook 派发:CC hook 事件(stdin JSON)→ 各 hook 处理器。
// 铁律 fail-open:任何内部错误/panic/未知载荷一律 exit 0 空输出,绝不挡工具调用。
// 调试面:HC_DEBUG=1 时每次派发落一行日志到 <项目根>/.claude/state/hook-debug.log。
use serde_json::{json, Value};
use std::io::Read;

pub fn run(name: &str) -> i32 {
    let r = std::panic::catch_unwind(|| dispatch(name));
    match r {
        Ok(Ok((stdout, _stderr))) => {
            if let Some(s) = stdout {
                print!("{s}");
            }
            0
        }
        Ok(Err(e)) => {
            debug_log(name, &format!("error: {e}"));
            0 // fail-open:处理器错误不挡道
        }
        Err(_) => {
            debug_log(name, "panic");
            0
        }
    }
}

type HookResult = Result<(Option<String>, Option<String>), String>;

fn dispatch(name: &str) -> HookResult {
    let mut raw = String::new();
    let _ = std::io::stdin().read_to_string(&mut raw);
    let v: Value = if raw.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(&raw).map_err(|e| format!("stdin parse: {e}"))?
    };
    debug_log(name, &raw);
    match name {
        "tool-hint-pre" => tool_hint_pre(&v),
        "tool-hint-post" => tool_hint_post(&v),
        "tool-hint-fail" => tool_hint_fail(&v),
        "tool-hint-edit" => comment_hint(&v),
        _ => Err(format!("unknown hook: {name}(合法:tool-hint-pre | tool-hint-post | tool-hint-fail | tool-hint-edit)")),
    }
}

// ── 本地 debug 日志(替代远程遥测)──
// HC_DEBUG=1 开启;落 <项目根>/.claude/state/hook-debug.log(无项目根则跳过)。
// 一行一条:时间戳 hook 名 + 摘要(stdin 截断到 400 字符)。
fn debug_log(name: &str, detail: &str) {
    if std::env::var("HC_DEBUG").ok().as_deref() != Some("1") {
        return;
    }
    let cwd = std::env::var("CLAUDE_PROJECT_DIR")
        .or_else(|_| std::env::var("PWD"))
        .unwrap_or_default();
    let Some(root) = crate::util::project_root(&cwd) else { return };
    let dir = root.join(".claude/state");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let snippet: String = detail.chars().take(400).collect();
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("hook-debug.log"))
        .and_then(|mut f| {
            use std::io::Write;
            writeln!(f, "{now} {name} {snippet}")
        });
}

// 盘符反斜杠路径(X:\)在 Git Bash 会被 mangle → 改写为正斜杠;由 tool-hint-pre 的
// bash-fix-win-paths 规则驱动(rewrite_win_paths 执行)。
// X: followed by a slash: translate every backslash inside the path segment
// (until whitespace/quote) to '/'.
pub fn fix_win_paths(cmd: &str) -> String {
    let bytes = cmd.as_bytes();
    let mut out = String::with_capacity(cmd.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let at_drive = b.is_ascii_alphabetic()
            && i + 2 < bytes.len()
            && bytes[i + 1] == b':'
            && (bytes[i + 2] == 0x5c || bytes[i + 2] == b'/');
        if at_drive {
            out.push(b as char);
            out.push(':');
            i += 2;
            while i < bytes.len() {
                let c = bytes[i];
                if c.is_ascii_whitespace() || c == b'"' || c == 0x27 {
                    break;
                }
                if c == 0x5c {
                    out.push('/');
                    i += 1;
                } else {
                    let l = utf8_len(c);
                    out.push_str(&cmd[i..(i + l).min(cmd.len())]);
                    i += l;
                }
            }
        } else {
            let l = utf8_len(b);
            out.push_str(&cmd[i..(i + l).min(cmd.len())]);
            i += l;
        }
    }
    out
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else if b >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

// ── tool-hint-pre:PreToolUse(Bash)——规则集驱动门 ──
// 基础 hook:iii-guard / bash-fix 是它的规则(plugins/harness-hooks/rules/tool-hint-pre.json)。
// 规则查找:CLAUDE_PLUGIN_ROOT/rules/ → 内嵌默认;文件坏/缺 → fail-open 空输出。
#[derive(serde::Deserialize)]
struct PreRule {
    name: String,
    kind: String, // deny | rewrite
    when: PreWhen,
    #[serde(default)]
    message: String,
    #[serde(default)]
    action: String,
}

#[derive(serde::Deserialize)]
struct PreWhen {
    tool: String,
    #[serde(default)]
    command_has_word: Option<String>,
    #[serde(default)]
    command_contains: Option<String>,
    #[serde(default)]
    not_contains: Option<String>,
    #[serde(default)]
    flag_num_ge: Option<FlagNumGe>,
    #[serde(default)]
    platform: Option<String>,
}

#[derive(serde::Deserialize)]
struct FlagNumGe {
    flag: String,
    min: u64,
}

fn tool_hint_pre(v: &Value) -> HookResult {
    let rules = load_pre_rules();
    let mut hint: Option<&PreRule> = None;
    for r in &rules {
        if !rule_matches(r, v) {
            continue;
        }
        match r.kind.as_str() {
            "deny" => return Ok((Some(deny_pre(&r.message)), None)),
            "rewrite" if r.action == "win_paths_to_forward_slash" => {
                if let Some(out) = rewrite_win_paths(v) {
                    return Ok((Some(out), None));
                }
            }
            "hint" => {
                if hint.is_none() {
                    hint = Some(r);
                }
            }
            _ => {}
        }
    }
    // hint:放行 + additionalContext(不 deny 不改写,软提示)
    if let Some(r) = hint {
        let out = json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "additionalContext": r.message
            }
        });
        return Ok((Some(out.to_string() + "\n"), None));
    }
    Ok((None, None))
}

// hook 规范的规则发现面(README 规范):
// 1. 调用方插件(CLAUDE_PLUGIN_ROOT/rules/)——hook 从哪个插件注册,谁的规则先载
// 2. 全部已启用插件的 installPath/rules/(installed_plugins.json 扫描)
// 3. 编译内嵌默认兜底(规则文件全丢不裸奔)
// 同名规则首见优先;deny 规则全部评估。
fn load_pre_rules() -> Vec<PreRule> {
    #[derive(serde::Deserialize)]
    struct RulesFile {
        rules: Vec<PreRule>,
    }
    let mut seen_names: Vec<String> = Vec::new();
    let mut out: Vec<PreRule> = Vec::new();
    let mut sources: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(root) = std::env::var("CLAUDE_PLUGIN_ROOT") {
        sources.push(std::path::Path::new(&root).join("rules/tool-hint-pre.json"));
    }
    for (_name, install) in crate::util::installed_plugins() {
        sources.push(install.join("rules/tool-hint-pre.json"));
    }
    for p in sources {
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let Ok(f) = serde_json::from_str::<RulesFile>(&text) else { continue };
        for r in f.rules {
            if seen_names.contains(&r.name) {
                continue;
            }
            seen_names.push(r.name.clone());
            out.push(r);
        }
    }
    if out.is_empty() {
        let fallback = include_str!("../../../plugins/harness-hooks/rules/tool-hint-pre.json");
        if let Ok(f) = serde_json::from_str::<RulesFile>(fallback) {
            return f.rules;
        }
    }
    out
}

fn rule_matches(r: &PreRule, v: &Value) -> bool {
    let tool = v.get("tool_name").and_then(|t| t.as_str()).unwrap_or("");
    if !r.when.tool.is_empty() && tool != r.when.tool {
        return false;
    }
    let cmd = v
        .get("tool_input")
        .and_then(|t| t.get("command"))
        .and_then(|c| c.as_str())
        .unwrap_or("");
    if let Some(w) = &r.when.command_has_word {
        if !crate::util::has_word(cmd, w) {
            return false;
        }
    }
    if let Some(s) = &r.when.command_contains {
        if !cmd.contains(s.as_str()) {
            return false;
        }
    }
    if let Some(s) = &r.when.not_contains {
        if cmd.contains(s.as_str()) {
            return false;
        }
    }
    if let Some(f) = &r.when.flag_num_ge {
        match cli_timeout_flag(cmd, &f.flag) {
            Some(n) if n >= f.min => {}
            _ => return false,
        }
    }
    if let Some(p) = &r.when.platform {
        let is_win = cfg!(windows);
        if (p == "windows") != is_win {
            return false;
        }
    }
    true
}

// 提取指定旗标的数值(含融合形 --flag=N);命令里多处出现取最大。
fn cli_timeout_flag(cmd: &str, flag: &str) -> Option<u64> {
    let fused = format!("{flag}=");
    let mut max: Option<u64> = None;
    let toks: Vec<&str> = cmd.split_whitespace().collect();
    let mut i = 0;
    while i < toks.len() {
        let t = toks[i];
        let val = if let Some(rest) = t.strip_prefix(&fused) {
            Some(rest.to_string())
        } else if t == flag {
            toks.get(i + 1).map(|s| s.to_string())
        } else {
            None
        };
        if let Some(s) = val {
            if let Ok(n) = s.trim().parse::<u64>() {
                max = Some(max.map_or(n, |m: u64| m.max(n)));
            }
        }
        i += 1;
    }
    max
}

fn deny_pre(message: &str) -> String {
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": message
        }
    })
    .to_string()
        + "\n"
}

// bash-fix 动作执行器:盘符反斜杠路径改写正斜杠(仅 Windows 规则会路由到这里)
fn rewrite_win_paths(v: &Value) -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    let cmd = v
        .get("tool_input")
        .and_then(|t| t.get("command"))
        .and_then(|c| c.as_str())?;
    let fixed = fix_win_paths(cmd);
    if fixed == cmd {
        return None;
    }
    Some(
        json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "allow",
                "updatedInput": { "command": fixed }
            }
        })
        .to_string()
            + "\n",
    )
}

fn tool_hint_post(v: &Value) -> HookResult {
    let Some(cmd) = v.get("tool_input").and_then(|t| t.get("command")).and_then(|c| c.as_str()) else {
        return Ok((None, None));
    };
    let mut hints: Vec<String> = Vec::new();
    if cmd.trim_start().starts_with("powershell ") {
        hints.push("The Bash command used `powershell` (Windows PowerShell 5.1). Prefer `pwsh` (PowerShell 7+): modern syntax, side-by-side by design. Add `-NoProfile` for scripts.".into());
    }
    if uses_bare_python(cmd) {
        hints.push("python/pip ran without uv. Prefer uv: `uv run <script.py>` (PEP 723 inline metadata) for single-file scripts; `uv run` inside a project for multi-file.".into());
    }
    if hints.is_empty() {
        return Ok((None, None));
    }
    let out = json!({
        "hookSpecificOutput": {
            "hookEventName": "PostToolUse",
            "additionalContext": hints.join(" ")
        }
    });
    Ok((Some(out.to_string() + "\n"), None))
}

// ── tool-hint-fail:PostToolUseFailure(Bash),失败修复提示 ──
fn tool_hint_fail(v: &Value) -> HookResult {
    let Some(cmd) = v.get("tool_input").and_then(|t| t.get("command")).and_then(|c| c.as_str()) else {
        return Ok((None, None));
    };
    let b = cmd.as_bytes();
    let has_win_path = b.windows(3).any(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && w[2] == b'\\');
    let mut hints: Vec<String> = Vec::new();
    if has_win_path {
        hints.push("The Bash command contains Windows backslash paths (e.g. C:\\ or D:\\foo\\bar). In Git Bash backslashes are escape characters — replace ALL of them with forward slashes: D:\\foo\\bar should be D:/foo/bar.".into());
    }
    if uses_bare_python(cmd) {
        hints.push("python/pip failed without uv. Prefer uv: `uv run <script.py>` for single-file scripts (PEP 723 inline metadata), `uv run` inside a project; uv manages the environment automatically.".into());
    }
    if hints.is_empty() {
        return Ok((None, None));
    }
    let out = json!({
        "hookSpecificOutput": {
            "hookEventName": "PostToolUseFailure",
            "additionalContext": hints.join(" ")
        }
    });
    Ok((Some(out.to_string() + "\n"), None))
}

// ── tool-hint-edit(PostToolUse)/comment_hint:注释纪律轻提示 ──
// 编辑落盘后的 additionalContext:提示历史轨迹噪声(日期/迁自/更名自)不进注释。
fn comment_hint(v: &Value) -> HookResult {
    let Some(fp) = v.get("tool_input").and_then(|t| t.get("file_path")).and_then(|f| f.as_str()) else {
        return Ok((None, None));
    };
    let ext = std::path::Path::new(fp)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    if !matches!(ext, "rs" | "ts" | "js" | "py" | "sh" | "go" | "java") {
        return Ok((None, None));
    }
    let Some(content) = v.get("tool_response").and_then(|r| r.get("content")).and_then(|c| c.as_str()) else {
        // Edit/Write 的 PostToolUse 载荷不一定带文件内容——做只读检查
        let Ok(text) = std::fs::read_to_string(fp) else {
            return Ok((None, None));
        };
        return noise_hint(&text);
    };
    noise_hint(content)
}

fn noise_hint(text: &str) -> HookResult {
    let words = ["回看", "迁自", "迁移自", "更名自", "formerly", "migrated from", "renamed from"];
    let hit = words.iter().find(|w| text.contains(*w));
    match hit {
        Some(w) => Ok((Some(json!({
            "hookSpecificOutput": {
                "hookEventName": "PostToolUse",
                "additionalContext": format!("Comment contains history-trace noise (`{w}`). Comments state the current WHY only; history (dates, migrations, renames, retired pieces) belongs in git commit messages. Rewrite these.")
            }
        }).to_string() + "\n"), None)),
        None => Ok((None, None)),
    }
}

fn uses_bare_python(cmd: &str) -> bool {
    let py_words = ["python", "python3", "pip", "pip3", "pytest", "mypy", "ruff"];
    let uv_words = ["uv", "conda", "pipx", "poetry"];
    let uses_py = py_words.iter().any(|w| crate::util::has_word(cmd, w));
    let uses_uv = uv_words.iter().any(|w| crate::util::has_word(cmd, w));
    uses_py && !uses_uv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn venv_detection() {
        assert!(uses_bare_python("python script.py"));
        assert!(uses_bare_python("pip install foo"));
        assert!(uses_bare_python("cd x && pytest -q"));
        assert!(!uses_bare_python("uv run pytest"));
        assert!(!uses_bare_python("pythons --help"));
        assert!(!uses_bare_python("ls"));
    }

    #[test]
    fn win_path_fix() {
        assert_eq!(fix_win_paths("cat D:\\repos\\x\\f.rs"), "cat D:/repos/x/f.rs");
        assert_eq!(fix_win_paths("cat /d/repos/x/f.rs"), "cat /d/repos/x/f.rs");
        assert_eq!(fix_win_paths("echo C:\\a\\\\b"), "echo C:/a//b");
    }

    #[test]
    fn noise_words_hit() {
        let r = noise_hint("// 迁自 v1 文件\nlet x = 1;").unwrap();
        assert!(r.0.unwrap().contains("history-trace"));
        let r2 = noise_hint("// ok comment").unwrap();
        assert!(r2.0.is_none());
    }

    #[test]
    fn pre_rules_deny_and_pass() {
        // deny/rewrite 全链路:临时规则目录(不依赖机器上的真插件安装)
        let t = std::env::temp_dir().join("hc-rules-live");
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("rules")).unwrap();
        std::fs::write(
            t.join("rules/tool-hint-pre.json"),
            r#"{"rules":[
                {"name":"t-deny-timeout","kind":"deny","when":{"tool":"Bash","command_has_word":"iii","command_contains":" call ","flag_num_ge":{"flag":"--timeout-ms","min":120000}},"message":"blocked long call"},
                {"name":"t-deny-observe","kind":"deny","when":{"tool":"Bash","command_has_word":"iii","command_contains":" observe","not_contains":"--once"},"message":"blocked observe"}
            ]}"#,
        )
        .unwrap();
        let prev = std::env::var("CLAUDE_PLUGIN_ROOT").ok();
        std::env::set_var("CLAUDE_PLUGIN_ROOT", &t);
        // 长阻塞 → deny
        let v = json!({"tool_name": "Bash", "tool_input": {"command": "iii call -n ccoe grok::run --timeout-ms 900000 prompt=x"}});
        let r = tool_hint_pre(&v).unwrap();
        assert!(r.0.unwrap().contains("deny"));
        // 正常短超时 → 放行
        let v2 = json!({"tool_name": "Bash", "tool_input": {"command": "iii call -n ccoe herdr::read::status --timeout-ms 30000"}});
        let r2 = tool_hint_pre(&v2).unwrap();
        assert!(r2.0.is_none());
        // observe 无 --once → deny
        let v3 = json!({"tool_name": "Bash", "tool_input": {"command": "iii observe -n ccoe herdr::on-event"}});
        let r3 = tool_hint_pre(&v3).unwrap();
        assert!(r3.0.unwrap().contains("deny"));
        // observe 带 --once → 放行
        let v4 = json!({"tool_name": "Bash", "tool_input": {"command": "iii observe -n ccoe herdr::on-event --once"}});
        let r4 = tool_hint_pre(&v4).unwrap();
        assert!(r4.0.is_none());
        match prev {
            Some(v) => std::env::set_var("CLAUDE_PLUGIN_ROOT", v),
            None => std::env::remove_var("CLAUDE_PLUGIN_ROOT"),
        }
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn pre_rules_hint_kind() {
        // hint 规则:放行 + additionalContext 软提示
        let t = std::env::temp_dir().join("hc-rules-hint");
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("rules")).unwrap();
        std::fs::write(
            t.join("rules/tool-hint-pre.json"),
            r#"{"rules":[{"name":"t-hint-clamp","kind":"hint","when":{"tool":"Bash","flag_num_ge":{"flag":"--timeout","min":600001}},"message":"use run_in_background"}]}"#,
        )
        .unwrap();
        let prev = std::env::var("CLAUDE_PLUGIN_ROOT").ok();
        std::env::set_var("CLAUDE_PLUGIN_ROOT", &t);
        let v = json!({"tool_name": "Bash", "tool_input": {"command": "pytest --timeout 900000"}});
        let r = tool_hint_pre(&v).unwrap();
        let out = r.0.unwrap();
        assert!(out.contains("additionalContext"));
        assert!(out.contains("use run_in_background"));
        assert!(!out.contains("deny"));
        match prev {
            Some(x) => std::env::set_var("CLAUDE_PLUGIN_ROOT", x),
            None => std::env::remove_var("CLAUDE_PLUGIN_ROOT"),
        }
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn flag_extract() {
        assert_eq!(cli_timeout_flag("iii call --timeout-ms 900000 x", "--timeout-ms"), Some(900000));
        assert_eq!(cli_timeout_flag("iii call --timeout-ms=600000 x", "--timeout-ms"), Some(600000));
        assert_eq!(cli_timeout_flag("iii call x", "--timeout-ms"), None);
        assert_eq!(cli_timeout_flag("iii call --timeout-ms 100 --timeout-ms 500 x", "--timeout-ms"), Some(500));
    }

    #[test]
    fn pre_rules_parse() {
        // 内嵌兜底规则文件可解析(空集:iii-guard 规则已下线,bash-fix 迁 harness-bash)
        let fallback = include_str!("../../../plugins/harness-hooks/rules/tool-hint-pre.json");
        #[derive(serde::Deserialize)]
        struct RF {
            rules: Vec<PreRule>,
        }
        let f: RF = serde_json::from_str(fallback).expect("parse");
        assert!(f.rules.is_empty());
    }

    #[test]
    fn pre_rules_multi_source_dedup() {
        // 多源发现:同名规则首见优先——构造两个临时规则目录验证去重
        let t1 = std::env::temp_dir().join("hc-rules-t1");
        let t2 = std::env::temp_dir().join("hc-rules-t2");
        let _ = std::fs::remove_dir_all(&t1);
        let _ = std::fs::remove_dir_all(&t2);
        std::fs::create_dir_all(t1.join("rules")).unwrap();
        std::fs::create_dir_all(t2.join("rules")).unwrap();
        std::fs::write(
            t1.join("rules/tool-hint-pre.json"),
            r#"{"rules":[{"name":"dup-rule","kind":"deny","when":{"tool":"Bash"},"message":"first"}]}"#,
        )
        .unwrap();
        std::fs::write(
            t2.join("rules/tool-hint-pre.json"),
            r#"{"rules":[{"name":"dup-rule","kind":"deny","when":{"tool":"Bash"},"message":"second"}]}"#,
        )
        .unwrap();
        // 单测环境 CLAUDE_PLUGIN_ROOT 指向 t1,installed_plugins 可能扫到真插件——
        // 这里只验证 t1 的规则以首见生效
        let prev = std::env::var("CLAUDE_PLUGIN_ROOT").ok();
        std::env::set_var("CLAUDE_PLUGIN_ROOT", &t1);
        let rules = load_pre_rules();
        let dup = rules.iter().find(|r| r.name == "dup-rule").unwrap();
        assert_eq!(dup.message, "first");
        match prev {
            Some(v) => std::env::set_var("CLAUDE_PLUGIN_ROOT", v),
            None => std::env::remove_var("CLAUDE_PLUGIN_ROOT"),
        }
        let _ = std::fs::remove_dir_all(&t1);
        let _ = std::fs::remove_dir_all(&t2);
    }
}
