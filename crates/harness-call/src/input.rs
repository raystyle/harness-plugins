// stdin JSON 解析:六字段一次读入(替代原 statusline.sh 头部 6 发 jq)。
// 字段全容错:缺 = 默认值,不炸渲染。
use serde_json::Value;
use std::io::Read;

pub struct Input {
    pub model: String,
    pub ctx_pct: i64,
    pub ctx_used: i64,
    pub ctx_total: i64,
    pub duration_ms: i64,
    pub session_id: String,
    pub cwd: String,
}

fn get_s(v: &Value, path: &[&str], default: &str) -> String {
    let mut cur = v;
    for k in path {
        cur = match cur.get(*k) {
            Some(x) => x,
            None => return default.to_string(),
        };
    }
    cur.as_str().unwrap_or(default).to_string()
}

fn get_i(v: &Value, path: &[&str]) -> i64 {
    let mut cur = v;
    for k in path {
        cur = match cur.get(*k) {
            Some(x) => x,
            None => return 0,
        };
    }
    cur.as_i64().unwrap_or(0)
}

pub fn read() -> Input {
    let mut s = String::new();
    let _ = std::io::stdin().read_to_string(&mut s);
    let v: Value = serde_json::from_str(&s).unwrap_or(Value::Null);

    let cu = v.get("context_window").and_then(|c| c.get("current_usage"));
    let used: i64 = ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"]
        .iter()
        .map(|k| cu.and_then(|u| u.get(k)).and_then(|x| x.as_i64()).unwrap_or(0))
        .sum();

    let cwd = {
        let c = get_s(&v, &["workspace", "current_dir"], "");
        if c.is_empty() {
            get_s(&v, &["cwd"], "")
        } else {
            c
        }
    };

    Input {
        model: get_s(&v, &["model", "display_name"], "Unknown"),
        ctx_pct: get_i(&v, &["context_window", "used_percentage"]),
        ctx_used: used,
        ctx_total: get_i(&v, &["context_window", "context_window_size"]),
        duration_ms: get_i(&v, &["cost", "total_duration_ms"]),
        session_id: get_s(&v, &["session_id"], "unknown"),
        cwd,
    }
}
