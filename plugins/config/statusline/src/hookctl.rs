// hook 派发器:`harness-call hook <name>` — plugin.json 三注册的唯一入口。
// 纪律面吸收自 itsthecsguy/ratchet(MIT;ratchet-hook/src/lib.rs 的 exit
// discipline),精简改名:
//   - 任何内部错误/panic/未知载荷 → exit 0 + 空输出(fail-open,绝不挡工具调用)
//   - PreToolUse 改写命令时才输出 JSON(hookSpecificOutput),否则静默
//   - 每次运行落 runlog(成败+毫秒),statusline HOOK 行消费
//   - deadline:5s 超时强制放行(harness 的 hook timeout 兜底,这里防自身悬挂)
use crate::runlog;
use serde_json::{json, Value};
use std::io::Read;
use std::time::Instant;

pub fn run(name: &str) -> i32 {
    let t0 = Instant::now();
    let mut body = String::new();
    let _ = std::io::stdin().read_to_string(&mut body);

    // fail-open 包裹:panic 也吞掉,exit 0
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
        let session_id = v
            .get("session_id")
            .and_then(|x| x.as_str())
            .unwrap_or("unknown")
            .to_string();
        let (out, err) = dispatch(name, &v);
        if let Some(o) = out {
            print!("{o}");
        }
        (session_id, err)
    }));

    match outcome {
        Ok((sid, err)) => {
            let ms = t0.elapsed().as_millis();
            if ms > 5000 {
                runlog::record(&sid, name, false, ms, Some("deadline"));
            } else {
                runlog::record(&sid, name, err.is_none(), ms, err.as_deref());
            }
            0
        }
        Err(_) => 0, // panic = fail-open,不落账(session 可能都没解析出来)
    }
}

// 返回 (stdout, err)。None stdout = 静默;err Some = 记账但已放行。
fn dispatch(name: &str, v: &Value) -> (Option<String>, Option<String>) {
    let r = match name {
        "bash-fix" => bash_fix(v),
        "git-add" => git_add(v),
        "error-fix-hint" => error_fix_hint(v),
        _ => Err(format!("unknown hook: {name}")),
    };
    r.unwrap_or_else(|e| (None, Some(e)))
}

// ── bash-fix:Windows Git Bash 编码/路径/venv 前缀注入(原 bash-fix.sh 移植)──
fn bash_fix(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    let cmd = v
        .get("tool_input")
        .and_then(|t| t.get("command"))
        .and_then(|c| c.as_str())
        .unwrap_or("");
    if cmd.is_empty() {
        return Ok((Some("{\"continue\":true}\n".into()), None));
    }

    // Windows 专用面:chcp(MSYS/Git Bash)+ MSYS 路径保护;macOS/Linux 跳过
    let is_windows = cfg!(windows);
    let mut prefix: Vec<String> = vec![];
    if is_windows {
        prefix.push("chcp.com 65001 > /dev/null 2>&1".into());
        if std::env::var("MSYS_NO_PATHCONV").is_err() {
            prefix.push("export MSYS_NO_PATHCONV=1".into());
        }
        if std::env::var("MSYS2_ARG_CONV_EXCL").is_err() {
            prefix.push("export MSYS2_ARG_CONV_EXCL='*'".into());
        }
    }
    // UTF-8 环境面:三平台通用(仅缺省时注入)
    for (env, val) in [
        ("PYTHONUTF8", "1"),
        ("PYTHONIOENCODING", "utf-8"),
        ("LESSCHARSET", "utf-8"),
        ("LANG", "C.UTF-8"),
        ("LC_ALL", "C.UTF-8"),
    ] {
        if std::env::var(env).is_err() {
            prefix.push(format!("export {env}={val}"));
        }
    }

    // venv 探测:直接 python/pip 系命令且无 uv/conda/pipx/poetry 时,找 .venv/venv
    if let Some(vroot) = detect_venv(cmd) {
        prefix.push(format!("source \"{vroot}/activate\""));
    }

    let modified = format!("{}; {}", prefix.join("; "), cmd);
    let out = json!({
        "continue": true,
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "allow",
            "updatedInput": { "command": modified }
        }
    });
    Ok((Some(out.to_string() + "\n"), None))
}

// 原 bash 判定:python|pip|pip3|pytest|mypy|black|ruff|flake8|pylint 词边界出现,
// 且无 uv|conda|pipx|poetry。纯字符扫描,不引 regex 依赖。
pub fn wants_venv(cmd: &str) -> bool {
    let py = [
        "python", "pip", "pip3", "pytest", "mypy", "black", "ruff", "flake8", "pylint",
    ];
    let alt = ["uv", "conda", "pipx", "poetry"];
    let has = |names: &[&str]| {
        names.iter().any(|n| {
            let bytes = cmd.as_bytes();
            let mut start = 0;
            while let Some(i) = cmd[start..].find(n) {
                let b = start + i;
                let e = b + n.len();
                // 词边界 = 前后都不是字母/数字/下划线,等价原 bash
                // grep -qE '(^|\s|;|&&|\|)name\b'(含其无害误报:echo python
                // 也激活 venv——bash 版同款行为,刻意保持一致)
                let before_ok =
                    b == 0 || !(bytes[b - 1].is_ascii_alphanumeric() || bytes[b - 1] == b'_');
                let after_ok =
                    e >= bytes.len() || !(bytes[e].is_ascii_alphanumeric() || bytes[e] == b'_');
                if before_ok && after_ok {
                    return true;
                }
                start = b + 1;
            }
            false
        })
    };
    has(&py) && !has(&alt)
}

fn detect_venv(cmd: &str) -> Option<String> {
    if !wants_venv(cmd) {
        return None;
    }
    let cwd = std::env::current_dir().ok()?;
    for c in [".venv", "venv"] {
        let d = cwd.join(c);
        for sub in ["Scripts", "bin"] {
            if d.join(sub).join("activate").is_file() {
                return Some(d.join(sub).to_string_lossy().replace('\\', "/"));
            }
        }
    }
    None
}

// ── git-add:Write/Edit/MultiEdit 后自动 stage(原 git-add.sh 移植)──
fn git_add(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    let fp = v
        .get("tool_input")
        .and_then(|t| t.get("file_path"))
        .and_then(|f| f.as_str())
        .unwrap_or("");
    if fp.is_empty() || !std::path::Path::new(fp).is_file() {
        return Ok((None, None));
    }
    for pat in [
        "/node_modules/", "/.git/", "/dist/", "/build/", "/__pycache__/", "/.venv/", "/venv/",
        "/.next/",
    ] {
        let norm = fp.replace('\\', "/");
        if norm.contains(pat) {
            return Ok((None, None));
        }
    }
    // 归属仓:向上找最近 .git(目录=submodule 时是文件);仓外静默退出
    let mut dir = std::path::Path::new(fp)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let mut repo = None;
    loop {
        if dir.join(".git").exists() {
            repo = Some(dir.clone());
            break;
        }
        if !dir.pop() {
            break;
        }
    }
    let Some(repo) = repo else {
        return Ok((None, None));
    };
    let _ = std::process::Command::new("git")
        .args(["-C", &repo.to_string_lossy(), "add", fp])
        .output();
    Ok((None, None))
}

// ── error-fix-hint:Bash 失败命令的路径/PowerShell 语法提示(原 error-fix-hint.sh 移植)──
fn error_fix_hint(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    if v.get("tool_name").and_then(|t| t.as_str()) != Some("Bash") {
        return Ok((Some(
            "{\"hookSpecificOutput\":{\"hookEventName\":\"PostToolUseFailure\"}}\n".into(),
        ), None));
    }
    let cmd = v
        .get("tool_input")
        .and_then(|t| t.get("command"))
        .and_then(|c| c.as_str())
        .unwrap_or("");

    // 盘符反斜杠路径 X:\ 判定(原 jq test("[A-Za-z]:\\\\"))
    let has_win_path = {
        let b = cmd.as_bytes();
        b.windows(3).any(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && w[2] == b'\\')
    };

    let ps_cmdlets = [
        "Get-ChildItem", "Get-Content", "Set-Content", "ForEach-Object", "Where-Object",
        "Select-Object", "Remove-Item", "New-Item", "Test-Path", "Copy-Item", "Move-Item",
        "Out-File", "Write-Host", "Write-Output", "Start-Process", "Invoke-WebRequest",
        "Import-Module",
    ];
    let has_ps = ps_cmdlets.iter().any(|c| cmd.contains(c));

    let ctx = if has_win_path {
        Some("The Bash command failed and contains Windows backslash paths (e.g. C:\\ or D:\\). In Git Bash, backslashes are escape characters: \\t becomes tab, \\n becomes newline, \\o becomes o, etc. Replace ALL backslashes in file paths with forward slashes: D:\\foo\\bar should be D:/foo/bar. Never use backslashes in Bash file paths on Windows.")
    } else if has_ps {
        Some("The Bash command failed because it uses PowerShell cmdlets (Get-ChildItem, ForEach-Object, Set-Content, etc.). The Bash tool runs in Git Bash (POSIX shell), NOT PowerShell. Rewrite the command using standard Unix tools: ls/find instead of Get-ChildItem, cat/sed instead of Get-Content/Set-Content, etc. If you need PowerShell, use the PowerShell tool instead.")
    } else {
        None
    };

    let out = match ctx {
        Some(c) => json!({
            "hookSpecificOutput": {
                "hookEventName": "PostToolUseFailure",
                "additionalContext": c
            }
        }),
        None => json!({"hookSpecificOutput":{"hookEventName":"PostToolUseFailure"}}),
    };
    Ok((Some(out.to_string() + "\n"), None))
}
