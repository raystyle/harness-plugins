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
    let sp = crate::telemetry::start(format!("hook.{name}").as_str());
    let mut body = String::new();
    let _ = std::io::stdin().read_to_string(&mut body);

    // hook 面分两类:
    //   - Windows 修复类(bash-fix/bash-hint):只服务 Windows,其他平台
    //     静默放行零开销;
    //   - runtime-detect(SessionStart 环境探测):三平台通用,agent 开工前
    //     知道本机装了什么。
    let windows_only = matches!(name, "bash-fix" | "tool-hint-fail");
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
        let cwd = v.get("cwd").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let (out, err) = dispatch(name, &v);
        if let Some(o) = out {
            print!("{o}");
        }
        (session_id, cwd, err)
    }));

    match outcome {
        Ok((sid, cwd, err)) => {
            let ms = t0.elapsed().as_millis();
            // 遥测 span 带成败与错误码:openobserve 按 ok=false / err 过滤即错误分析道
            let (ok, err_note) = if ms > 5000 {
                (false, Some("deadline"))
            } else {
                (err.is_none(), err.as_deref())
            };
            let mut sp = sp
                .attr("ms", &ms.to_string())
                .attr("ok", if ok { "1" } else { "0" });
            if let Some(e) = err_note {
                sp = sp.attr("err", e);
            }
            sp.finish();
            runlog::record(&sid, name, ok, ms, err_note, &cwd);
            0
        }
        Err(_) => 0, // panic = fail-open,不落账(session 可能都没解析出来)
    }
}

// 返回 (stdout, err)。None stdout = 静默;err Some = 记账但已放行。
fn dispatch(name: &str, v: &Value) -> (Option<String>, Option<String>) {
    let r = match name {
        "bash-fix" => bash_fix(v),
        "tool-hint-fail" => error_fix_hint(v),
        "tool-hint-post" => python_uv_hint(v),
        "md-guard" => md_guard(v),
        "comment-hint" => comment_hint(v),
        "flow-guard" => flow_guard(v),
        "runtime-detect" => runtime_detect(v),
        "session-archive" => session_archive(v),
        _ => Err(format!("unknown hook: {name}")),
    };
    r.unwrap_or_else(|e| (None, Some(e)))
}

// ── session-archive:SessionEnd 会话归档(transcript 增量镜像)──
// transcript 增量镜像到 <cwd>/.claude/sessions/<id>.jsonl + INDEX.md 行
// (实体 gitignore,索引进 git;--resume <path> 可恢复)。判例全收:
//   - 字节游标增量(transcript 是 append-only JSONL;全量拷贝会每次重写 22MB+)
//   - 前缀校验防拼接损坏:归档不是源严格前缀(源被重写/替换)→ 全量重写
//   - session_id 形校验防路径穿越(../x 不能进 join)
//   - HC_SESSION_ARCHIVE=0 退出(transcript 可能带贴入的机密)
fn session_archive(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    if std::env::var("HC_SESSION_ARCHIVE").as_deref() == Ok("0") {
        return Ok((None, None)); // 用户显式关
    }
    let (Some(sid), Some(tp), Some(cwd)) = (
        v.get("session_id").and_then(|x| x.as_str()),
        v.get("transcript_path").and_then(|x| x.as_str()),
        v.get("cwd").and_then(|x| x.as_str()),
    ) else {
        return Ok((None, None));
    };
    // 形校验:UUID/字母数字连字符,首字符字母数字,≤128
    let ok_shape = sid.len() <= 128
        && !sid.is_empty()
        && sid.chars().next().map(|c| c.is_ascii_alphanumeric()).unwrap_or(false)
        && sid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !ok_shape {
        return Ok((None, Some("session id failed shape validation".into())));
    }
    let src = std::path::Path::new(tp);
    if !src.is_file() {
        // 常态:SessionEnd 触发时 transcript 可能已轮转/清理(clear 等)。
        // 静默跳过,不记失败——归档是补漏性动作,不该在 HOOK 行显红。
        return Ok((None, None));
    }

    // 项目根定位(ADR-0006):子目录 cwd 上溯到真根;定位失败 = 原子暴露
    // (Err → runlog/遥测记 fail,状态栏可见 ✗,零写入,绝不落半路目录)
    let Some(root) = crate::util::project_root(cwd) else {
        return Err(format!("项目定位失败:{cwd} 向上无 .git/.claude 标记,归档不落盘"));
    };
    let dir = root.join(".claude/sessions");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dst = dir.join(format!("{sid}.jsonl"));
    append_tail(src, &dst).map_err(|e| e.to_string())?;

    // INDEX.md:同 session 重归档替行,新归档插顶
    let reason = v.get("reason").and_then(|x| x.as_str()).unwrap_or("other");
    let line = format!("| {} | {sid} | {reason} |", iso_today());
    let idx = dir.join("INDEX.md");
    let header = [
        "# Sessions — 会话归档索引(jsonl 实体不进 git,--resume <path> 可恢复)",
        "",
        "| 日期 | session | 结束原因 |",
        "| ---- | ------- | -------- |",
    ];
    let index_text = match std::fs::read_to_string(&idx) {
        Ok(existing) => {
            let rows: Vec<String> = existing
                .lines()
                .filter(|r| {
                    !r.is_empty()
                        && !r.starts_with("# ")
                        && !r.contains("| 日期 |")
                        && !r.contains("| ---- |")
                        && !r.contains(&format!("| {sid} |"))
                        && !r.contains(&format!("| {sid}|"))
                })
                .map(String::from)
                .collect();
            let mut all = vec![line];
            all.extend(rows);
            let mut out: Vec<String> = header.iter().map(|s| s.to_string()).collect();
            out.extend(all);
            out.join("\n") + "\n"
        }
        Err(_) => {
            let mut out: Vec<String> = header.iter().map(|s| s.to_string()).collect();
            out.push(line);
            out.join("\n") + "\n"
        }
    };
    std::fs::write(&idx, index_text).map_err(|e| e.to_string())?;
    // 成功路径:err 字段必须 None——记账道(err.is_none() = ok)。
    // 归档路径信息走 stderr 不进 runlog 的 ok 判定。
    eprintln!("session-archive: {} -> {}", sid, dst.display());
    Ok((None, None))
}

// 增量镜像:字节游标;归档不是源前缀(重写/截断)→ 全量重写
fn append_tail(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    let src_data = std::fs::read(src)?;
    if !dst.exists() {
        return std::fs::write(dst, &src_data);
    }
    let dst_size = std::fs::metadata(dst)?.len() as usize;
    if src_data.len() == dst_size {
        return Ok(());
    }
    let is_prefix = src_data.len() >= dst_size
        && src_data[..dst_size] == std::fs::read(dst)?[..dst_size];
    if !is_prefix {
        return std::fs::write(dst, &src_data);
    }
    let mut f = std::fs::OpenOptions::new().append(true).open(dst)?;
    f.write_all(&src_data[dst_size..])
}

// UTC 日期(索引行用,无时区依赖)
fn iso_today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = secs / 86400;
    // civil-from-days(Howard Hinnant 算法,无 chrono 依赖)
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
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
    let cfg = hints_cfg();
    let uv = cfg.get("uv");
    let py = uv.map(|u| cfg_strs(u, "py_commands")).unwrap_or_default();
    let alt = uv.map(|u| cfg_strs(u, "alt_commands")).unwrap_or_default();
    has_word(cmd, &py) && !has_word(cmd, &alt)
}

// 词边界命中:任一名字在 cmd 中前后均非字母/数字/下划线。
// 等价原 bash grep -qE '(^|\s|;|&&|\|)name\b'(含其无害误报:echo python
// 也命中——bash 版同款行为,刻意保持一致)。String 入参形:hint 配置
// 词表(Vec<String>)与静态表同用。
fn has_word(cmd: &str, names: &[impl AsRef<str>]) -> bool {
    names.iter().any(|n| {
        let n = n.as_ref();
        let bytes = cmd.as_bytes();
        let mut start = 0;
        while let Some(i) = cmd[start..].find(n) {
            let b = start + i;
            let e = b + n.len();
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

// ── tool-hint-post:PostToolUse(含成功)轻提示 ──
// 成功也值得说的两件事(轻提示,不构成错误修复语气):
//   - powershell(5.1)→ pwsh:成功跑通也不该继续用遗留壳(用户裁定 2026-12-04);
//   - python/pip 无 uv → uv-tool skill(不只失败后;用户裁定 2026-12-03)。
// powershell 优先于 python:壳级选择影响整条命令。
fn python_uv_hint(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    let tool = v.get("tool_name").and_then(|t| t.as_str()).unwrap_or("");
    if tool != "Bash" {
        return Ok((None, None));
    }
    let cmd = v
        .get("tool_input")
        .and_then(|t| t.get("command"))
        .and_then(|c| c.as_str())
        .unwrap_or("");
    let cfg = hints_cfg();
    let legacy = cfg.get("shell").map(|s| cfg_str(s, "legacy")).unwrap_or_default();
    let shell_hint = cfg.get("shell").map(|s| cfg_str(s, "hint")).unwrap_or_default();
    let uv = cfg.get("uv");
    let py = uv.map(|u| cfg_strs(u, "py_commands")).unwrap_or_default();
    let alt = uv.map(|u| cfg_strs(u, "alt_commands")).unwrap_or_default();
    let uv_hint = uv.map(|u| cfg_str(u, "hint")).unwrap_or_default();
    let ctx = if !legacy.is_empty() && cmd.contains(&legacy) {
        Some(shell_hint)
    } else if has_word(cmd, &py) && !has_word(cmd, &alt) {
        Some(uv_hint)
    } else {
        None
    };
    let Some(c) = ctx else {
        return Ok((None, None));
    };
    Ok((Some(json!({
        "hookSpecificOutput": {
            "hookEventName": "PostToolUse",
            "additionalContext": c
        }
    }).to_string() + "\n"), None))
}

// ── comment-hint:PostToolUse(Edit|Write|MultiEdit)注释纪律轻提示 ──
// 注释只写当前为什么(非显然约束/不变量/workaround);历史轨迹(日期戳、
// 迁移叙事、退役注记、会话黑话)归 git 提交信息,不归注释。提示不阻断。
fn comment_hint(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    let tool = v.get("tool_name").and_then(|t| t.as_str()).unwrap_or("");
    if tool != "Edit" && tool != "Write" && tool != "MultiEdit" {
        return Ok((None, None));
    }
    let path = v
        .get("tool_input")
        .and_then(|t| t.get("file_path"))
        .and_then(|f| f.as_str())
        .unwrap_or("")
        .replace('\\', "/");
    let code_ext = [
        ".rs", ".py", ".go", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".c", ".h", ".cpp", ".hpp",
        ".java", ".rb", ".sh", ".ps1",
    ];
    if !code_ext.iter().any(|e| path.ends_with(e)) {
        return Ok((None, None));
    }
    let mut text = String::new();
    if let Some(c) = v.get("tool_input").and_then(|t| t.get("content")).and_then(|x| x.as_str()) {
        text.push_str(c);
    }
    if let Some(n) = v.get("tool_input").and_then(|t| t.get("new_string")).and_then(|x| x.as_str()) {
        text.push('\n');
        text.push_str(n);
    }
    if let Some(es) = v.get("tool_input").and_then(|t| t.get("edits")).and_then(|x| x.as_array()) {
        for e in es {
            if let Some(n) = e.get("new_string").and_then(|x| x.as_str()) {
                text.push('\n');
                text.push_str(n);
            }
        }
    }
    let hits = comment_noise(&text);
    if hits.is_empty() {
        return Ok((None, None));
    }
    let lines = hits
        .iter()
        .map(|(ln, s)| format!("  L{ln}: {}", s.chars().take(90).collect::<String>()))
        .collect::<Vec<_>>()
        .join("\n");
    Ok((Some(json!({
        "hookSpecificOutput": {
            "hookEventName": "PostToolUse",
            "additionalContext": format!("Code comments contain history-trace noise. Comments state the current WHY only (non-obvious constraints, invariants, workarounds); history (dates, migrations, renames, retired pieces, session verdicts) belongs to git commit messages. Rewrite these:\n{lines}")
        }
    }).to_string() + "\n"), None))
}

// 命中 = 注释行含日期戳或历史叙事词;返回 (行号, 行内容)。
pub(crate) fn comment_noise(text: &str) -> Vec<(usize, String)> {
    let cfg = hints_cfg();
    let hist: Vec<String> = cfg_strs(&cfg, "comment_noise_words");
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start();
        let is_comment = t.starts_with("//") || t.starts_with('#') || t.starts_with('*') || t.starts_with("/*");
        if !is_comment {
            continue;
        }
        let has_date = {
            let b = t.as_bytes();
            b.windows(10).any(|w| {
                w.len() == 10
                    && w[0] == b'2' && w[1] == b'0'
                    && w[2].is_ascii_digit() && w[3].is_ascii_digit()
                    && w[4] == b'-'
                    && w[5].is_ascii_digit() && w[6].is_ascii_digit()
                    && w[7] == b'-'
                    && w[8].is_ascii_digit() && w[9].is_ascii_digit()
            })
        };
        if has_date || hist.iter().any(|h| t.contains(h.as_str())) {
            out.push((i + 1, t.trim().to_string()));
            if out.len() >= 3 {
                break;
            }
        }
    }
    out
}
// 与 lint relations md_governance 同源同数据(各仓 .claude/evo.json
// lint.relations 声明 allow/exclude),无声明 = 门未启用,静默放行。
// 语义分界:fail-open 只护内部错;白名单未命中 = deny 本职。
// 路径判例:file_path 可能是反斜杠 Windows 绝对路径——先归一再剥仓相对。
fn md_guard(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    let tool = v.get("tool_name").and_then(|t| t.as_str()).unwrap_or("");
    if tool != "Edit" && tool != "Write" && tool != "MultiEdit" {
        return Ok((None, None));
    }
    let raw = v
        .get("tool_input")
        .and_then(|t| t.get("file_path"))
        .and_then(|f| f.as_str())
        .unwrap_or("");
    if raw.is_empty() {
        return Ok((None, None));
    }
    // 归一:反斜杠→正斜杠;剥盘符/家目录前缀,取仓相对形
    let norm = raw.replace('\\', "/");
    let lowered = norm.to_ascii_lowercase();
    if !lowered.ends_with(".md") {
        return Ok((None, None));
    }
    let cwd = v.get("cwd").and_then(|x| x.as_str()).unwrap_or("");
    let rel_path = match crate::util::project_root(cwd) {
        Some(root) => {
            let root_s = root.to_string_lossy().replace('\\', "/");
            norm.strip_prefix(&root_s)
                .map(|s| s.trim_start_matches('/').to_string())
                .unwrap_or_else(|| norm.clone())
        }
        None => norm.clone(),
    };
    // 声明读取:无 .claude/evo.json 或无 md_governance = no-op(项目未启用此门)
    let Some(root) = crate::util::project_root(cwd) else {
        return Ok((None, None));
    };
    let Some(cfg) = crate::util::read_json(&root.join(".claude/evo.json")) else {
        return Ok((None, None));
    };
    let rel = cfg
        .get("lint")
        .and_then(|l| l.get("relations"))
        .and_then(|r| r.as_array())
        .and_then(|rels| {
            rels.iter()
                .find(|r| r.get("kind").and_then(|k| k.as_str()) == Some("md_governance"))
        });
    let Some(rel) = rel else {
        return Ok((None, None));
    };
    let allow: Vec<String> = rel
        .get("allow")
        .and_then(|a| a.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_default();
    if allow.is_empty() {
        return Ok((None, None));
    }
    let exclude: Vec<String> = rel
        .get("exclude")
        .and_then(|e| e.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_default();
    if exclude.iter().any(|x| crate::evo::relations::glob_match_pub(x, &rel_path)) {
        return Ok((None, None));
    }
    if allow.iter().any(|x| crate::evo::relations::glob_match_pub(x, &rel_path)) {
        return Ok((None, None));
    }
    // 白名单未命中 = deny 本职
    let out = json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": format!(
                "{rel_path} 不在项目 md 白名单(.claude/evo.json lint.relations md_governance.allow)。项目管理类内容走 brain-md vault(brainmd skill:决策 decision-NNNN 笔记/计划/研究/追踪);常规面(README/CHANGELOG/CLAUDE.md/AGENTS.md)已在白名单;确需新 md 则把 glob 补进该仓 evo.json 声明"
            )
        }
    });
    Ok((Some(out.to_string() + "\n"), None))
}

// ── flow-guard:PreToolUse(Edit|Write|MultiEdit)流程期文件边界门 ──
// 流程运行中,当前节点的 write glob 之外的文件被改 → deny(流程没约束住手);
// 无进行中流程 = 静默放行(md-guard 管 md 白名单,此门管流程边界)。
// read 是声明面不 deny(提示层:flow status 可查本节点该读什么)。
fn flow_guard(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    let tool = v.get("tool_name").and_then(|t| t.as_str()).unwrap_or("");
    if tool != "Edit" && tool != "Write" && tool != "MultiEdit" {
        return Ok((None, None));
    }
    let raw = v
        .get("tool_input")
        .and_then(|t| t.get("file_path"))
        .and_then(|f| f.as_str())
        .unwrap_or("");
    if raw.is_empty() {
        return Ok((None, None));
    }
    let cwd = v.get("cwd").and_then(|x| x.as_str()).unwrap_or("");
    let Some(root) = crate::util::project_root(cwd) else {
        return Ok((None, None));
    };
    let norm = raw.replace('\\', "/");
    let rel_path = norm
        .strip_prefix(&root.to_string_lossy().replace('\\', "/"))
        .map(|s| s.trim_start_matches('/').to_string())
        .unwrap_or_else(|| norm.clone());
    // 查进行中 run 的当前节点(run 表 running + steps 无 pending 依赖即"当前"太复杂;
    // 实用形:取 running run 里所有 pending 节点的 write 并集——流程未收,这些节点都还没动)
    let Some(conn) = crate::flow::open_guard_db(&root) else {
        return Ok((None, None));
    };
    let Some((flow, node, write)) = crate::flow::guard_boundary(&conn, &root) else {
        return Ok((None, None)); // 无进行中流程或无声明节点
    };
    if write.is_empty() {
        return Ok((None, None)); // 节点无 write 声明 = 无边界模式(数组形)
    }
    if write.iter().any(|g| crate::evo::relations::glob_match_pub(g, &rel_path)) {
        return Ok((None, None));
    }
    let out = json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": format!(
                "{rel_path} 不在流程 {flow} 待完成节点的 write 边界内(待完成节点 {} 声明写域: {})。流程运行中文件改动受节点边界约束——要改边界外的文件:①该文件属于后续节点,等流程走到再改;②边界声明错了,先更新 .claude/evo.json flows.{flow} 的 write glob;③此改动与流程无关,先收轮再改", node.join(","), write.join(" ")
            )
        }
    });
    Ok((Some(out.to_string() + "\n"), None))
}
fn error_fix_hint(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    // web-hint 面:WebFetch/WebSearch 失败 → 提示改走 search-fetch skill(servo-fetch,
    // 本机直连,不经 claude.ai 域名安检;实测 clickhouse.com 等域被 enterprise 面拦)
    let tool = v.get("tool_name").and_then(|t| t.as_str()).unwrap_or("");
    if tool == "WebFetch" || tool == "WebSearch" {
        let what = if tool == "WebSearch" { "搜索" } else { "抓取" };
        return Ok((Some(json!({
            "hookSpecificOutput": {
                "hookEventName": "PostToolUseFailure",
                "additionalContext": format!(
                    "The {} tool failed (domain verification / network restrictions). Use the search-fetch skill instead (context plugin): servo-fetch runs a local Servo browser engine, no claude.ai domain check. Bing search: servo-fetch \"https://www.bing.com/search?q=<urlencoded>\" --settle 3000 --js \"JSON.stringify(Array.from(document.querySelectorAll('li.b_algo h2 a')).slice(0,10).map(a=>({{t:a.innerText,u:a.href}})))\". Page fetch: servo-fetch \"<url>\" --format markdown. Full workflow and pitfalls: read the search-fetch skill.", what
                )
            }
        }).to_string() + "\n"), None));
    }
    if tool != "Bash" {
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

    let cfg = hints_cfg();
    let ps_cmdlets: Vec<String> = cfg_strs(&cfg, "ps_cmdlets");
    let has_ps = ps_cmdlets.iter().any(|c| cmd.contains(c.as_str()));

    let legacy = cfg.get("shell").map(|s| cfg_str(s, "legacy")).unwrap_or_default();
    let shell_hint = cfg.get("shell").map(|s| cfg_str(s, "hint")).unwrap_or_default();
    let has_powershell_word = !legacy.is_empty() && cmd.contains(&legacy);
    let uv = cfg.get("uv");
    let py = uv.map(|u| cfg_strs(u, "py_commands")).unwrap_or_default();
    let alt = uv.map(|u| cfg_strs(u, "alt_commands")).unwrap_or_default();
    let uv_hint = uv.map(|u| cfg_str(u, "hint")).unwrap_or_default();
    let py_hit = has_word(cmd, &py) && !has_word(cmd, &alt);
    let ctx: Option<String> = if has_win_path {
        Some("The Bash command failed and contains Windows backslash paths (e.g. C:\\ or D:\\). In Git Bash, backslashes are escape characters: \\t becomes tab, \\n becomes newline, \\o becomes o, etc. Replace ALL backslashes in file paths with forward slashes: D:\\foo\\bar should be D:/foo/bar. Never use backslashes in Bash file paths on Windows.".into())
    } else if has_powershell_word {
        Some(shell_hint)
    } else if has_ps {
        Some("The Bash command failed because it uses PowerShell cmdlets (Get-ChildItem, ForEach-Object, Set-Content, etc.). The Bash tool runs in Git Bash (POSIX shell), NOT PowerShell. Rewrite the command using standard Unix tools: ls/find instead of Get-ChildItem, cat/sed instead of Get-Content/Set-Content, etc. If you need PowerShell, run `pwsh -NoProfile -Command ...` (pwsh 7+, not the legacy `powershell`).".into())
    } else if py_hit {
        Some(uv_hint)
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
fn runtime_detect(v: &Value) -> Result<(Option<String>, Option<String>), String> {
    let manifest = load_runtimes();
    let cwd = v.get("cwd").and_then(|x| x.as_str()).unwrap_or("").to_string();

    let mut lines: Vec<String> = Vec::new();
    let mut health_notes: Vec<String> = Vec::new();
    for (group, items) in &manifest {
        let hits: Vec<String> = items
            .iter()
            .filter(|(_d, cmd)| on_path(cmd))
            .map(|(d, cmd)| {
                // 版本走 6h 缓存(--version 每次真 spawn,慢环境下几十个
                // 命令会拖爆 SessionStart;缓存一份在 state/,过期才真问)
                let ver = version_cached(cmd, &cwd).unwrap_or_else(|| "installed".into());
                // 健康面:带轻量子命令的命令(files/streams/ctxs/ports/pipes
                // 等原语),真跑一次看退出码——命令在但引擎缺位(如 ctxs 无
                // ClickHouse 凭据)时点名,agent 不盲撞
                if let Some(health) = HEALTH_PROBES.iter().find(|(c, _, _)| *c == cmd) {
                    if let Some(note) = health_probe(cmd, health.1) {
                        health_notes.push(format!("- {d}:{note}"));
                    }
                }
                format!("- {d}: {ver}")
            })
            .collect();
        if !hits.is_empty() {
            lines.push(format!("### {group}"));
            lines.extend(hits);
        }
    }
    if !health_notes.is_empty() {
        lines.push("### 健康告警(装了但不可用,按提示修)".into());
        lines.extend(health_notes);
    }
    // MCP 探测独立于 PATH 命令面(远程服务不在 PATH);每个端点一次轻握手
    let mut mcp_notes: Vec<String> = Vec::new();
    for (c, probe, hint) in HEALTH_PROBES.iter().filter(|(c, _, _)| c.starts_with("mcp:")) {
        if let Some(note) = mcp_health_probe(probe) {
            mcp_notes.push(format!("- {c}{note} → 修:{hint}"));
        }
    }
    if !mcp_notes.is_empty() {
        lines.push("### MCP 健康(agent 撞墙前点名)".into());
        lines.extend(mcp_notes);
    }
    let env_notes = env_snapshot_notes();
    if !env_notes.is_empty() {
        lines.push("### 环境快照漂移(变量指向已删目录;注册值已新时重启会话即愈)".into());
        lines.extend(env_notes);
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

// 健康探测面:(命令, 轻量子命令, 缺失时的修复 hint)。
// agent-primitives 五原语的引擎依赖(s5/ClickHouse/tailcat)缺位时,
// 命令在但不可用——探测首行输出非 usage/正常退出 → 点名 + hint 排错。
// MCP 探测:HTTP 端点轻量 initialize 握手(200 = 活);servo-fetch stdio 形
// 不在此面(本机二进制,--version 已由版本探测覆盖)。
const HEALTH_PROBES: &[(&str, &str, &str)] = &[
    ("files", "--version", "uv tool install --force git+https://github.com/raystyle/agent-primitives.git;s5 引擎缺位时查 s5 服务"),
    ("streams", "--version", "uv tool install --force git+https://github.com/raystyle/agent-primitives.git;s5 引擎缺位时查 s5 服务"),
    ("ctxs", "ls", "CTX_URL/CTX_CERT/CTX_KEY/CTX_CA 证书四键(mTLS)或旧形 CTX_USER/CTX_PASSWORD 缺位——设 ~/.ctx/reader.env 或 settings env"),
    ("ports", "--version", "uv tool install --force git+https://github.com/raystyle/agent-primitives.git;tailcat 引擎缺位时查 tailcat 服务"),
    ("pipes", "--version", "uv tool install --force git+https://github.com/raystyle/agent-primitives.git;tailcat 引擎缺位时查 tailcat 服务"),
    ("hc", "--help", "herdr-core 未正常响应——查 ~/.herdr/ 配置与 herder 服务状态"),
    ("alint", "--version", "cargo install alint 或 curl -fsSL https://alint.org/install.sh | bash(harness-call lint 的外部门;缺位时 relations 面照常把门"),
    ("gh-mcp", "--version", "uv tool install git+https://github.com/raystyle/gh-mcp(context 插件本地 stdio 形;远程 HTTP 形走 GH_MCP_HOST 环境变量,无需本地装"),
    ("mcp:gh-mcp", "http://${GH_MCP_HOST:-100.64.0.4}:8080/mcp", "gh-mcp 远程服务不可达——查 lan-linux 容器与服务状态"),
    ("mcp:openobserve", "${OPENOBSERVE_URL:-http://100.64.0.4:5080}/api/${OPENOBSERVE_ORG:-default}/mcp", "openobserve MCP 不可达——查 OO 容器(5080)与 .env 凭据"),
    ("mcp:brain-md", "http://${BRAIN_MD_HOST:-lan-linux2}:3000/mcp", "brain-md vault 不可达——查 lan-linux2 容器 ccoe-brain(3000)"),
];

// MCP 健康探测:POST initialize 轻握手。cmd 形 mcp:<name>,probe 是端点模板
// (env 展开后 curl);非 2xx/连不上 = 异常点名。与命令探测共用 hint 道。
fn mcp_health_probe(endpoint_tpl: &str) -> Option<String> {
    // 展开 ${VAR:-default}
    let mut ep = endpoint_tpl.to_string();
    while let Some(s) = ep.find("${") {
        let Some(e) = ep[s..].find('}').map(|i| s + i) else { break };
        let inner = &ep[s + 2..e];
        let (var, default) = inner.split_once(":-").unwrap_or((inner, ""));
        let val = std::env::var(var).unwrap_or_else(|_| default.to_string());
        ep = format!("{}{}{}", &ep[..s], val, &ep[e + 1..]);
    }
    let extra: Option<String> = if ep.contains(":8080/mcp") {
        std::env::var("GH_MCP_BEARER_TOKEN").ok().map(|t| format!("Authorization: Bearer {t}"))
    } else if ep.contains(":5080") {
        std::env::var("OPENOBSERVE_AUTH_TOKEN").ok().map(|t| format!("Authorization: {t}"))
    } else {
        None
    };
    let mut args: Vec<String> = vec!["-s".into(), "-o".into(), "/dev/null".into(),
        "-w".into(), "%{http_code}".into(), "-m".into(), "4".into(),
        "-X".into(), "POST".into(), ep.clone(),
        "-H".into(), "Content-Type: application/json".into(),
        "-H".into(), "Accept: application/json, text/event-stream".into()];
    if let Some(h) = extra {
        args.push("-H".into());
        args.push(h);
    }
    args.push("-d".into());
    args.push(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"probe","version":"1.0"}}}"#.into());
    let out = std::process::Command::new("curl").args(&args).output().ok()?;
    let code = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if code.starts_with('2') || code == "405" || code == "406" {
        None // 2xx 或方法语义码 = 服务活着
    } else {
        Some(format!(" 异常(HTTP {code})"))
    }
}

// 环境快照面:目录型变量指向已删目录(壳从退役前环境孵出,注册面已新、
// 会话继承旧值——本会话早些时候 CARGO_HOME=D:\ohmyenv\cargo 判例)。
// 只查"值存在但目录没了"这一种漂移;变量未设是合法态不报。
const ENV_DIR_VARS: &[&str] = &[
    "CARGO_HOME", "RUSTUP_HOME", "GOPATH", "GOCACHE", "GOROOT",
    "UV_CACHE_DIR", "UV_PYTHON_INSTALL_DIR", "UV_TOOL_BIN_DIR",
    "PIP_CACHE_DIR", "npm_config_cache", "BUN_INSTALL",
];
fn env_snapshot_notes() -> Vec<String> {
    ENV_DIR_VARS
        .iter()
        .filter_map(|&var| {
            let val = std::env::var(var).ok()?;
            if val.is_empty() {
                return None;
            }
            // GOPATH 可带多路径(Windows 分号)——逐段查,全死才报
            let sep = if cfg!(windows) { ';' } else { ':' };
            let dead: Vec<&str> = val
                .split(sep)
                .filter(|p| !p.trim().is_empty() && !std::path::Path::new(p).exists())
                .collect();
            if dead.is_empty() {
                None
            } else {
                Some(format!("- {var}={val} → 死目录:{}", dead.join(", ")))
            }
        })
        .collect()
}

// 探测一次轻量子命令:非零退出或输出含 structured error 指路 → Some(异常说明)
fn health_probe(cmd: &str, probe: &str) -> Option<String> {
    use std::process::Command;
    let out = Command::new(cmd)
        .arg(probe)
        .output()
        .ok()?;
    if out.status.success() {
        return None; // 健康
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let hint = HEALTH_PROBES
        .iter()
        .find(|(c, _, _)| *c == cmd)
        .map(|(_, _, h)| h.to_string())
        .unwrap_or_default();
    // 首行错误摘录(截 80 字)排错用
    let first_err = stderr
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("no stderr")
        .chars()
        .take(80)
        .collect::<String>();
    Some(format!(" 异常(exit {}):{first_err} → 修:{hint}", out.status.code().unwrap_or(-1)))
}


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

// hint 规则配置载入(runtimes.json 同道:插件包 hints.json,部署位
// ~/.config/harness-plugins/hints.json 覆盖,用户自持)。缺省回退内置默认。
// 词表与文案配置化;判定逻辑(词边界/路径检测)留引擎。
fn hints_cfg() -> Value {
    let deploy_root = crate::util::home().join(".config/harness-plugins");
    let paths = [
        deploy_root.join("hints.json"),
        std::path::PathBuf::from("hints.json"),
    ];
    for p in paths {
        if let Some(j) = crate::util::read_json(&p) {
            return j;
        }
    }
    default_hints()
}

fn default_hints() -> Value {
    serde_json::json!({
        "uv": {
            "py_commands": ["python", "python3", "pip", "pip3", "pytest", "mypy", "black", "ruff", "flake8", "pylint"],
            "alt_commands": ["uv", "conda", "pipx", "poetry"],
            "hint": "python/pip ran without uv. Prefer uv (uv-tool skill, dev plugin): single-file scripts use `uv run <script.py>` with inline PEP 723 metadata (`uv init --script` / `uv add --script <file> <pkgs>`); uv manages the environment automatically. Multi-file projects: `uv run` inside the project. Ephemeral dep: `uv run --with <pkg>`. Library pairings and pitfalls: read the uv-tool skill."
        },
        "shell": {
            "legacy": "powershell",
            "hint": "The Bash command used `powershell` (Windows PowerShell 5.1). Prefer `pwsh` (PowerShell 7+) going forward: side-by-side by design, keeps per-user sources when elevated, modern syntax. Add `-NoProfile` for scripts. Keep `powershell` only for 5.1-only system modules; inside PS7 use `Import-Module -UseWindowsPowerShell`."
        },
        "ps_cmdlets": ["Get-ChildItem", "Get-Content", "Set-Content", "ForEach-Object", "Where-Object", "Select-Object", "Remove-Item", "New-Item", "Test-Path", "Copy-Item", "Move-Item", "Out-File", "Write-Host", "Write-Output", "Start-Process", "Invoke-WebRequest", "Import-Module"],
        "comment_noise_words": ["回看", "迁自", "迁移自", "更名自", "退役", "旧位", "formerly", "migrated from", "renamed from"]
    })
}

fn cfg_strs(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

fn cfg_str(v: &Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

// runtimes.json 形:{"groups":[{"name": str, "items": [[显示名, 命令], ...]}]}
type RuntimeManifest = Vec<(String, Vec<(String, String)>)>;

fn parse_manifest(j: &Value) -> Option<RuntimeManifest> {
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
            if hit && (cfg!(windows) || e.path().is_file()) {
                return true;
            }
        }
    }
    false
}

// 版本探测带 6h 缓存:<项目根>/.claude/state/version-<cmd>.json {v}(ADR-0006 项目
// 自持;跨项目缓存不共享——探测的是同一台机,但账随项目走,定位失败只少缓存不报错
// ——探测本身可裸跑,缓存纯加速)。SessionStart 每 6h 才真 spawn 一轮 --version。
fn version_cached(cmd: &str, cwd: &str) -> Option<String> {
    let cache = crate::runlog::state_dir(cwd)?
        .join(format!("version-{}.json", cmd.replace(['/', '\\'], "_")));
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

#[cfg(test)]
mod tests {
    use super::{comment_hint, md_guard, python_uv_hint};
    use serde_json::json;

    fn hint(cmd: &str) -> Option<String> {
        let v = json!({"tool_name": "Bash", "tool_input": {"command": cmd}});
        python_uv_hint(&v).ok().and_then(|(o, _)| o)
    }

    #[test]
    fn post_hint_powershell() {
        let o = hint("powershell -Command Get-Date").unwrap();
        assert!(o.contains("pwsh"));
    }

    #[test]
    fn post_hint_python() {
        let o = hint("pip install foo").unwrap();
        assert!(o.contains("uv-tool"));
    }

    #[test]
    fn post_hint_quiet() {
        assert!(hint("ls -la").is_none());
        // powershell 优先于 python:同现时只提示壳级
        let o = hint("powershell -Command python x.py").unwrap();
        assert!(o.contains("pwsh") && !o.contains("uv-tool"));
        let v = json!({"tool_name": "Read", "tool_input": {}});
        assert!(python_uv_hint(&v).unwrap().0.is_none());
    }

    // ── md-guard:三坑路径判例(反斜杠归一/盘符绝对路径剥仓相对/无声明 no-op)──
    #[test]
    fn md_guard_windows_backslash_normalize() {
        let v = json!({
            "tool_name": "Write",
            "tool_input": {"file_path": "C:\\Users\\ray\\tmp-zh.md", "content": "x"},
            "cwd": "C:\\Users\\ray"
        });
        // cwd 无 .git/.claude(纯家目录)→ no-op(门未启用语义,不 deny)
        assert!(md_guard(&v).unwrap().0.is_none());
    }

    #[test]
    fn md_guard_not_md_passes() {
        let v = json!({"tool_name": "Write", "tool_input": {"file_path": "src/main.rs"}, "cwd": "."});
        assert!(md_guard(&v).unwrap().0.is_none());
    }

    #[test]
    fn md_guard_non_edit_tools_pass() {
        let v = json!({"tool_name": "Bash", "tool_input": {"command": "ls"}, "cwd": "."});
        assert!(md_guard(&v).unwrap().0.is_none());
    }

    // ── comment-hint:注释噪音判定(日期戳/历史叙事词)──
    #[test]
    fn comment_noise_date_and_history() {
        let hits = super::comment_noise(
            "// 2026-12-04 迁自 .adrs/flows.db\nlet x = 1;\n// 回看 2026-11-30:bash-hint 更名\n",
        );
        assert_eq!(hits.len(), 2);
    }

    #[test]
    fn comment_noise_clean_why_passes() {
        // 只写当前为什么:无日期戳无历史词,零命中
        assert!(super::comment_noise("// fail-open:内部错误不挡工具调用\nlet x = 1;\n").is_empty());
        // 非注释行不扫
        assert!(super::comment_noise("let s = \"2026-12-04\"; // normal\n").is_empty());
    }

    #[test]
    fn comment_hint_no_md_or_bash() {
        let md = json!({"tool_name": "Write", "tool_input": {"file_path": "README.md", "content": "2026-12-04"}});
        assert!(comment_hint(&md).unwrap().0.is_none());
        let sh = json!({"tool_name": "Bash", "tool_input": {"command": "ls"}});
        assert!(comment_hint(&sh).unwrap().0.is_none());
    }

    #[test]
    fn comment_hint_hits_on_write() {
        let v = json!({"tool_name": "Write", "tool_input": {"file_path": "src/main.rs", "content": "// 2026-12-04 迁自旧位\nfn main() {}"}});
        let o = comment_hint(&v).unwrap().0.unwrap();
        assert!(o.contains("history-trace noise"));
    }
}
