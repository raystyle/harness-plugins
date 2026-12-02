use serde_json::Value;
use std::collections::BTreeMap;

// trace:per-file 修改意图轨迹(自省流程的量化数据源)。
// 对 transcript JSONL 里每个 Edit/Write/MultiEdit 事件,取其前最近的用户
// prompt 与 thinking,产出意图时间线 + 四组数(文件/事件/prompt/中断)。
// 对 transcript JSONL 里每个 Edit/Write/MultiEdit 事件,取其前最近的用户
// prompt(驱动请求)与 thinking(背后计划),产出"这个文件为什么改、何时改、
// 按什么顺序改"的时间线 + 四组数(文件/事件/prompt/中断)。
struct TraceEvent {
    ts: String,
    file: String,
    prompt: String,
    intent: String,
    turn: usize,
}

pub fn trace(path: &str, limit: Option<&str>) -> Result<(), String> {
    let limit: usize = parse_limit(limit).unwrap_or(10);
    let text = std::fs::read_to_string(path).map_err(|e| format!("read {path}: {e}"))?;

    let mut events: Vec<TraceEvent> = Vec::new();
    let mut prompts = 0usize;
    let mut interrupts = 0usize;
    let mut turn = 0usize;
    let mut last_prompt = String::new();
    let mut last_intent = String::new();

    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if line.contains("[Request interrupted") {
            interrupts += 1;
        }
        let Ok(j) = serde_json::from_str::<Value>(line) else { continue };
        let ts = j.get("timestamp").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let msg = match j.get("message") {
            Some(m) => m,
            None => continue,
        };
        let blocks = match msg.get("content").and_then(|c| c.as_array()) {
            Some(b) => b,
            None => continue,
        };
        let entry_type = j.get("type").and_then(|t| t.as_str());
        if entry_type == Some("user") {
            // 真实 prompt:文本块、非工具结果回显、非系统注入(< 开头)
            let text_block = blocks
                .iter()
                .find_map(|b| b.get("text").and_then(|t| t.as_str()))
                .unwrap_or("");
            let is_tool_result = blocks.iter().any(|b| b.get("type").and_then(|t| t.as_str()) == Some("tool_result"));
            if !text_block.trim().is_empty() && !is_tool_result && !text_block.starts_with('<') {
                prompts += 1;
                turn += 1;
                last_prompt = compact(text_block, 120);
                last_intent.clear();
            }
            continue;
        }
        // assistant 面收事件:transcript 里 attachment/api-request 等非 assistant 行
        // 也带 message.content 数组(镜像 tool_use 块,pve-mcp 合并档实抓 18 条
        // 重复计数)——只有 type==assistant 的行才是事件源
        if entry_type != Some("assistant") {
            continue;
        }
        for b in blocks {
            match b.get("type").and_then(|t| t.as_str()) {
                Some("thinking") => {
                    if let Some(t) = b.get("thinking").and_then(|x| x.as_str()).or_else(|| b.get("text").and_then(|x| x.as_str())) {
                        last_intent = compact(t, 120);
                    }
                }
                Some("tool_use") => {
                    let name = b.get("name").and_then(|x| x.as_str()).unwrap_or("");
                    if !matches!(name, "Edit" | "Write" | "MultiEdit") {
                        continue;
                    }
                    let fp = b
                        .pointer("/input/file_path")
                        .and_then(|x| x.as_str())
                        .unwrap_or("");
                    if fp.is_empty() {
                        continue;
                    }
                    events.push(TraceEvent {
                        ts: ts.clone(),
                        file: fp.replace('\\', "/"),
                        prompt: last_prompt.clone(),
                        intent: last_intent.clone(),
                        turn,
                    });
                }
                _ => {}
            }
        }
    }

    // 按文件聚合
    let mut by_file: BTreeMap<String, Vec<&TraceEvent>> = BTreeMap::new();
    for e in &events {
        by_file.entry(e.file.clone()).or_default().push(e);
    }
    let mut files: Vec<(&String, &Vec<&TraceEvent>)> = by_file.iter().collect();
    files.sort_by_key(|(_, evs)| std::cmp::Reverse(evs.len()));

    println!(
        "session: files={} events={} prompts={} interrupts={}",
        by_file.len(),
        events.len(),
        prompts,
        interrupts
    );
    for (f, evs) in files.iter().take(limit) {
        println!("  {} ×{}  [{}..{}]", shorten(f), evs.len(), ts_hms(evs.first()), ts_hms(evs.last()));
        let mut last_turn = usize::MAX;
        for e in evs.iter() {
            if e.turn != last_turn && !e.prompt.is_empty() {
                println!("    \"{}\"", e.prompt);
                if !e.intent.is_empty() {
                    println!("      ↳ {}", e.intent);
                }
                last_turn = e.turn;
            }
        }
    }
    Ok(())
}

// CSI/OSC/控制符剥离(transcript 是不可信输出,防 OSC 52 剪贴板写)
fn compact(s: &str, max: usize) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    while let Some(&n) = chars.peek() {
                        chars.next();
                        if n.is_ascii_alphabetic() {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    for n in chars.by_ref() {
                        if n == '\x07' || n == '\x1b' {
                            break;
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        if !c.is_control() {
            out.push(c);
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.chars().count() > max {
        let cut: String = out.chars().take(max).collect();
        format!("{cut}…")
    } else {
        out
    }
}

fn shorten(p: &str) -> String {
    let parts: Vec<&str> = p.split('/').collect();
    if parts.len() <= 3 {
        p.to_string()
    } else {
        format!("…/{}", parts[parts.len() - 3..].join("/"))
    }
}

// ISO 时间戳取 HH:MM:SS(2026-12-02T06:46:05… → 06:46:05);非形/缺省 → "-"
fn ts_hms(e: Option<&&TraceEvent>) -> String {
    let ts = e.map(|e| e.ts.as_str()).unwrap_or("");
    // 空或前 11 字符不足 → 非法形
    if ts.len() < 11 || !ts.as_bytes()[..11].is_ascii() {
        return "-".into();
    }
    let end = ts.len().min(19);
    let slice = &ts[11..end];
    if slice.len() == 8 && slice.as_bytes()[2] == b':' && slice.as_bytes()[5] == b':' {
        slice.to_string()
    } else {
        "-".into()
    }
}


// --limit 归一:两 token(`--limit N`)/ 融合形 `--limitN` / 裸数字位置形
pub fn limit_arg(rest: &[String]) -> Option<String> {
    for (i, a) in rest.iter().enumerate() {
        if a == "--limit" {
            return rest.get(i + 1).cloned();
        }
        if let Some(n) = a.strip_prefix("--limit") {
            if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
                return Some(n.to_string());
            }
        }
    }
    rest.get(1)
        .filter(|a| !a.is_empty() && a.chars().all(|c| c.is_ascii_digit()))
        .cloned()
}

// limit 值解析:None → 默认 10;非法形 → None(测试断言用)
pub fn parse_limit(s: Option<&str>) -> Option<usize> {
    s.and_then(|l| l.parse().ok())
}

// 时间戳安全形(测试桥):非法回 "-"
#[cfg_attr(not(test), allow(dead_code))]
pub fn ts_hms_for(ts: &str) -> String {
    let e = TraceEvent {
        ts: ts.to_string(),
        file: String::new(),
        prompt: String::new(),
        intent: String::new(),
        turn: 0,
    };
    ts_hms(Some(&&e))
}
