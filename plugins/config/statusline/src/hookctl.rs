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

    // hook 面分两类:
    //   - Windows 修复类(bash-fix/error-fix-hint):只服务 Windows,其他平台
    //     静默放行零开销;
    //   - runtime-detect(SessionStart 环境探测):三平台通用,agent 开工前
    //     知道本机装了什么。
    let windows_only = matches!(name, "bash-fix" | "error-fix-hint");
    if windows_only && !cfg!(windows) {
        return 0;
    }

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
        "error-fix-hint" => error_fix_hint(v),
        "runtime-detect" => runtime_detect(v),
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

    let mut prefix: Vec<String> = vec![
        "chcp.com 65001 > /dev/null 2>&1".into(),
    ];
    if std::env::var("MSYS_NO_PATHCONV").is_err() {
        prefix.push("export MSYS_NO_PATHCONV=1".into());
    }
    if std::env::var("MSYS2_ARG_CONV_EXCL").is_err() {
        prefix.push("export MSYS2_ARG_CONV_EXCL='*'".into());
    }
    // UTF-8 环境面(仅缺省时注入)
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

// ── runtime-detect:SessionStart 环境探测(三平台)──
// 本机装了哪些运行时/命令,additionalContext 注入会话开头,agent 开工即知,
// 不盲试不存在的命令。探测清单不硬编码:插件自带 runtimes.json,部署位
// ~/.config/harness-plugins/runtimes.json 覆盖(用户自持,插件升级不冲掉)。
// 探测只读不写,失败静默(fail-open)。
fn runtime_detect(_v: &Value) -> Result<(Option<String>, Option<String>), String> {
    let manifest = load_runtimes();

    let mut lines: Vec<String> = Vec::new();
    for (group, items) in &manifest {
        let hits: Vec<String> = items
            .iter()
            .filter(|(_d, cmd)| on_path(cmd))
            .map(|(d, cmd)| {
                // 版本走 6h 缓存(--version 每次真 spawn,慢环境下几十个
                // 命令会拖爆 SessionStart;缓存一份在 state/,过期才真问)
                let ver = version_cached(cmd).unwrap_or_else(|| "installed".into());
                format!("- {d}: {ver}")
            })
            .collect();
        if !hits.is_empty() {
            lines.push(format!("### {group}"));
            lines.extend(hits);
        }
    }

    let ctx = format!(
        "## 本机运行时/命令环境(SessionStart 探测)\n{}\n(不在清单 = 未装;别盲试不存在的命令)",
        lines.join("\n")
    );
    let out = json!({
        "hookSpecificOutput": {
            "hookEventName": "SessionStart",
            "additionalContext": ctx
        }
    });
    Ok((Some(out.to_string() + "\n"), None))
}

// 探测清单:(组名, [(显示名, 命令)])。来源优先级:
//   1. ~/.config/harness-plugins/runtimes.local.json — 用户自持,升级不冲
//   2. ~/.config/harness-plugins/runtimes.json — setup 从插件包刷新的随版清单
//   3. 相对路径 runtimes.json(开发态在插件根直接跑)
// 全缺/格式坏 → 极简内核清单,不炸。
fn load_runtimes() -> Vec<(String, Vec<(String, String)>)> {
    let deploy_root = crate::util::home().join(".config/harness-plugins");
    let paths = [
        deploy_root.join("runtimes.local.json"),
        deploy_root.join("runtimes.json"),
        std::path::PathBuf::from("runtimes.json"),
    ];
    for p in paths {
        if let Some(j) = crate::util::read_json(&p) {
            if let Some(m) = parse_manifest(&j) {
                return m;
            }
        }
    }
    vec![(
        "核心".into(),
        [("node", "node"), ("python", "python"), ("rustc", "rustc"), ("go", "go"), ("git", "git")]
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
    )]
}

// runtimes.json 形:{"groups":[{"name": str, "items": [[显示名, 命令], ...]}]}
fn parse_manifest(j: &Value) -> Option<Vec<(String, Vec<(String, String)>)>> {
    let groups = j.get("groups")?.as_array()?;
    let mut out = Vec::new();
    for g in groups {
        let name = g.get("name")?.as_str()?.to_string();
        let items = g.get("items")?.as_array()?;
        let mut iv = Vec::new();
        for it in items {
            let a = it.as_array()?;
            let (d, c) = (
                a.first()?.as_str()?.to_string(),
                a.get(1)?.as_str()?.to_string(),
            );
            if !d.is_empty() && !c.is_empty() {
                iv.push((d, c));
            }
        }
        if !iv.is_empty() {
            out.push((name, iv));
        }
    }
    (!out.is_empty()).then_some(out)
}

// 存在性零 spawn:直扫 PATH 目录(三平台;比 where/command -v 快且不惊杀软)。
// Windows 比对 .exe/.cmd/.bat/.ps1 扩展,POSIX 比对可执行位。
fn on_path(cmd: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else { return false };
    let exts: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat", ".ps1", ""]
    } else {
        &[""]
    };
    for dir in std::env::split_paths(&paths) {
        let Ok(es) = std::fs::read_dir(&dir) else { continue };
        for e in es.flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            let hit = exts.iter().any(|x| name.eq_ignore_ascii_case(&format!("{cmd}{x}")));
            if hit {
                if cfg!(windows) || e.path().is_file() {
                    return true;
                }
            }
        }
    }
    false
}

// 版本探测带 6h 缓存:state/version-<cmd>.json {v}。SessionStart 每 6h
// 才真 spawn 一轮 --version,慢环境(杀软/网盘期 1-4s/spawn)不拖启动。
fn version_cached(cmd: &str) -> Option<String> {
    let cache = crate::runlog::state_dir().join(format!("version-{}.json", cmd.replace(['/', '\\'], "_")));
    if let Some(j) = crate::util::read_json(&cache) {
        let fresh = crate::util::file_age_secs(&cache)
            .map(|a| a <= 6 * 3600)
            .unwrap_or(false);
        if fresh {
            return j.get("v").and_then(|x| x.as_str()).map(String::from);
        }
    }
    let v = version_of(cmd)?;
    if let Ok(vs) = serde_json::to_string(&v) {
        let _ = std::fs::write(&cache, format!("{{\"v\":{vs}}}"));
    }
    Some(v)
}

fn version_of(cmd: &str) -> Option<String> {
    use std::process::Command;
    let flag = if cmd == "python" || cmd == "python3" {
        "-V"
    } else {
        "--version"
    };
    let out = Command::new(cmd)
        .arg(flag)
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let s = String::from_utf8_lossy(if out.stdout.is_empty() { &out.stderr } else { &out.stdout });
    let first = s.lines().next()?.trim().to_string();
    // 非版本行(帮助文本/横幅等)宁可不要:识别常见版本形态
    // (v?N.N / N.N / name N.N / "name (info)" 带 N.N);认不出退 installed
    let looks_like_version = |t: &str| {
        let digits = t
            .split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .count();
        digits >= 2 && t.len() < 60
    };
    if looks_like_version(&first) {
        // 截 60 字,去多行编译信息
        let first: String = first.chars().take(60).collect();
        Some(first)
    } else {
        None
    }
}
