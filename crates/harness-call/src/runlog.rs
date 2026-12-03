// 会话 hook 运行日志(statusline HOOK 行的 runtime 数据源)。
// 模式吸收自 itsthecsguy/ratchet(MIT;其 ratchet-io state 面的 per-session
// 文件 + fail-open 记录),精简为单 jsonl 追加,不带其会话簿记全量。
// 落位(ADR-0006):<项目根>/.claude/state/hook-<sid>.jsonl——操作数据项目
// 自持;项目根定位失败 = 原子暴露错误(零写入),绝不静默落全局/错目录。
use crate::util::{file_age_secs, project_root};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn state_dir(cwd: &str) -> Option<PathBuf> {
    project_root(cwd).map(|root| root.join(".claude/state"))
}

fn session_file(cwd: &str, session_id: &str) -> Option<PathBuf> {
    state_dir(cwd).map(|d| d.join(format!("hook-{session_id}.jsonl")))
}

/// 一次 hook 运行落账。session_id 空/unknown(载荷缺字段)时不落,不炸。
/// 项目根定位失败:零写入 + stderr 一行(原子暴露,不静默)。
pub fn record(session_id: &str, name: &str, ok: bool, ms: u128, err: Option<&str>, cwd: &str) {
    if session_id.is_empty() || session_id == "unknown" {
        return;
    }
    let Some(file) = session_file(cwd, session_id) else {
        eprintln!("runlog: 项目根定位失败(cwd={cwd},无 .git/.claude 标记)——跳过落账,绝不落全局");
        return;
    };
    let dir = file.parent().map(Path::to_path_buf).unwrap_or_default();
    let _ = std::fs::create_dir_all(&dir);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let mut line = json!({ "ts": ts, "name": name, "ok": ok, "ms": ms as u64 });
    if let Some(e) = err {
        line["err"] = json!(e.chars().take(200).collect::<String>());
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
    {
        let _ = writeln!(f, "{line}");
    }
    sweep(&dir);
}

// 7 天前的会话日志清掉(写道顺带 best-effort,失败静默)
fn sweep(dir: &PathBuf) {
    let Ok(es) = std::fs::read_dir(dir) else { return };
    for e in es.flatten() {
        let p = e.path();
        if file_age_secs(&p).map(|a| a > 7 * 86400).unwrap_or(false) {
            let _ = std::fs::remove_file(p);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunStatus {
    pub ok: bool,
    pub ms: u64,
}

/// 每名字取该会话最后一条记录(HOOK 行显示用)。
pub fn last_by_name(session_id: &str, cwd: &str) -> BTreeMap<String, RunStatus> {
    let mut out = BTreeMap::new();
    let Some(file) = session_file(cwd, session_id) else {
        return out;
    };
    let Ok(body) = std::fs::read_to_string(file) else {
        return out;
    };
    for line in body.lines() {
        let Ok(j) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        let (Some(name), Some(ok), Some(ms)) = (
            j.get("name").and_then(|x| x.as_str()),
            j.get("ok").and_then(|x| x.as_bool()),
            j.get("ms").and_then(|x| x.as_u64()),
        ) else {
            continue;
        };
        out.insert(
            name.to_string(),
            RunStatus { ok, ms },
        );
    }
    out
}
