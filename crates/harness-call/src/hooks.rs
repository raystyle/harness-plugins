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
        "bash-fix" => bash_fix(&v),
        "iii-guard" => iii_guard(&v),
        "tool-hint-post" => tool_hint_post(&v),
        "tool-hint-fail" => tool_hint_fail(&v),
        "tool-hint-edit" => comment_hint(&v),
        _ => Err(format!("unknown hook: {name}(合法:bash-fix | iii-guard | tool-hint-post | tool-hint-fail | tool-hint-edit)")),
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

// ── bash-fix:PreToolUse(Bash),Windows 修复 ──
// 盘符反斜杠路径(X:\)在 Git Bash 会被 mangle → 改写为正斜杠;只有 Windows 生效。
fn bash_fix(v: &Value) -> HookResult {
    if !cfg!(windows) {
        return Ok((None, None));
    }
    let Some(cmd) = v.get("tool_input").and_then(|t| t.get("command")).and_then(|c| c.as_str()) else {
        return Ok((None, None));
    };
    let fixed = fix_win_paths(cmd);
    if fixed == cmd {
        return Ok((None, None));
    }
    let out = json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "allow",
            "updatedInput": { "command": fixed }
        }
    });
    Ok((Some(out.to_string() + "\n"), None))
}

// D-backslash paths -> forward slashes: on seeing X: followed by a slash,
// translate every backslash inside the path segment (until whitespace/quote) to '/'.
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

// ── tool-hint-post:PostToolUse(Bash),成功也轻提示 ──
// ── iii-guard:PreToolUse(Bash)——iii 阻塞错形门 ──
// iii call 单条阻塞占用工具槽(120s 工具超时还会打成后台僵尸,worker 侧结果拿不到);
// iii observe 无 --once 是永不退的流。两条都 deny,指路非阻塞形。
fn iii_guard(v: &Value) -> HookResult {
    let tool = v.get("tool_name").and_then(|t| t.as_str()).unwrap_or("");
    if tool != "Bash" {
        return Ok((None, None));
    }
    let Some(cmd) = v.get("tool_input").and_then(|t| t.get("command")).and_then(|c| c.as_str()) else {
        return Ok((None, None));
    };
    let is_iii_call = crate::util::has_word(cmd, "iii") && cmd.contains(" call ");
    let is_iii_observe = crate::util::has_word(cmd, "iii") && cmd.contains(" observe");
    if !is_iii_call && !is_iii_observe {
        return Ok((None, None));
    }
    // 规则 1:iii call --timeout-ms >= 120000 = 长阻塞占槽
    if is_iii_call {
        if let Some(ms) = cli_timeout_ms(cmd) {
            if ms >= 120_000 {
                let reason = format!(
                    "iii call --timeout-ms {ms} 是长阻塞形:前台占死工具槽,CLI 超时先断,worker 侧结果拿不到"
                );
                return Ok((deny_iii(reason, cmd), None));
            }
        }
    }
    // 规则 2:iii observe 无 --once = 永不退的流订阅
    if is_iii_observe && !cmd.contains("--once") {
        return Ok((deny_iii(
            "iii observe 不带 --once 是持续流订阅:进程永不退出,工具槽僵尸".to_string(), cmd), None));
    }
    Ok((None, None))
}

// 提取命令里所有 --timeout-ms N(含融合形 --timeout-ms=N);取最大值判长阻塞。
fn cli_timeout_ms(cmd: &str) -> Option<u64> {
    let mut max: Option<u64> = None;
    let toks: Vec<&str> = cmd.split_whitespace().collect();
    let mut i = 0;
    while i < toks.len() {
        let t = toks[i];
        let val = if let Some(rest) = t.strip_prefix("--timeout-ms=") {
            Some(rest.to_string())
        } else if t == "--timeout-ms" {
            toks.get(i + 1).map(|s| s.to_string())
        } else {
            None
        };
        if let Some(v) = val {
            if let Ok(n) = v.trim().parse::<u64>() {
                max = Some(max.map_or(n, |m: u64| m.max(n)));
            }
        }
        i += 1;
    }
    max
}

fn deny_iii(reason: String, _cmd: &str) -> Option<String> {
    Some(
        json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": format!(
                    "iii 阻塞错形被拦:{reason}。非阻塞替代:① Bash run_in_background 跑本命令(完成即通知,不占槽)② Monitor 工具 watch 终态(watch 工具形)③ 引擎侧无状态形:shell::exec_bg + observe shell::on-job-finished、iii::durable::publish(队列,发完即走)、grok::start 等会话形(起完拿 id 轮询/收事件)。要持续监听事件流属程序化编排,写常驻脚本跑,不在会话内。"
                )
            }
        }).to_string() + "
",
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
    fn iii_guard_rules() {
        // 长阻塞 --timeout-ms >= 120000 → deny
        let v = json!({"tool_name": "Bash", "tool_input": {"command": "iii call -n ccoe grok::run --timeout-ms 900000 prompt=x"}});
        let r = iii_guard(&v).unwrap();
        assert!(r.0.unwrap().contains("deny"));
        // 正常短超时 → 放行
        let v2 = json!({"tool_name": "Bash", "tool_input": {"command": "iii call -n ccoe herdr::read::status --timeout-ms 30000"}});
        let r2 = iii_guard(&v2).unwrap();
        assert!(r2.0.is_none());
        // observe 无 --once → deny
        let v3 = json!({"tool_name": "Bash", "tool_input": {"command": "iii observe -n ccoe herdr::on-event"}});
        let r3 = iii_guard(&v3).unwrap();
        assert!(r3.0.unwrap().contains("deny"));
        // observe 带 --once → 放行
        let v4 = json!({"tool_name": "Bash", "tool_input": {"command": "iii observe -n ccoe herdr::on-event --once"}});
        let r4 = iii_guard(&v4).unwrap();
        assert!(r4.0.is_none());
    }

    #[test]
    fn cli_timeout_extract() {
        assert_eq!(cli_timeout_ms("iii call --timeout-ms 900000 x"), Some(900000));
        assert_eq!(cli_timeout_ms("iii call --timeout-ms=600000 x"), Some(600000));
        assert_eq!(cli_timeout_ms("iii call x"), None);
        assert_eq!(cli_timeout_ms("iii call --timeout-ms 100 --timeout-ms 500 x"), Some(500));
    }
}
