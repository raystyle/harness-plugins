// 会话 hook 运行日志(statusline HOOK 行的 runtime 数据源)。
// 模式吸收自 itsthecsguy/ratchet(MIT;其 ratchet-io state 面的 per-session
// 文件 + fail-open 记录),精简为单 jsonl 追加,不带其会话簿记全量。
use crate::util::{file_age_secs, home};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn state_dir() -> PathBuf {
    home().join(".config/harness-plugins/state")
}

fn session_file(session_id: &str) -> PathBuf {
    state_dir().join(format!("hook-{session_id}.jsonl"))
}

/// 一次 hook 运行落账。session_id 空/unknown(载荷缺字段)时不落,不炸。
pub fn record(session_id: &str, name: &str, ok: bool, ms: u128, err: Option<&str>) {
    if session_id.is_empty() || session_id == "unknown" {
        return;
    }
    let dir = state_dir();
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
        .open(session_file(session_id))
    {
        let _ = writeln!(f, "{line}");
    }
    sweep();
}

// 7 天前的会话日志清掉(写道顺带 best-effort,失败静默)
fn sweep() {
    let Ok(es) = std::fs::read_dir(state_dir()) else { return };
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
pub fn last_by_name(session_id: &str) -> BTreeMap<String, RunStatus> {
    let mut out = BTreeMap::new();
    let Ok(body) = std::fs::read_to_string(session_file(session_id)) else {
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
