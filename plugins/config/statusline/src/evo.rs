// evo 面统工具:trace(意图轨迹)/ graph(事实→派生边健康)/ lint(资产一致性)。
// 各仓 mjs/ts
// 变体收敛为单二进制三平台;项目差异面(边表/检查项)外置 .claude/evo.json,
// 不硬编码。入口:`harness-call evo <trace|graph|lint> [args]`,退出码
// 0=绿 / 1=有发现(lint/graph),trace 恒 0(分析面不设门)。
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub fn run(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("trace") => {
            let file = args.get(1);
            match file.map(|f| trace(f, limit_arg(&args[1..]).as_deref())) {
                Some(Ok(())) => 0,
                Some(Err(e)) => {
                    eprintln!("evo trace: {e}");
                    1
                }
                None => {
                    eprintln!("usage: harness-call evo trace <session.jsonl> [--limit N]");
                    2
                }
            }
        }
        Some("graph") => graph(args.get(1).map(String::as_str), args.get(2).map(String::as_str)),
        Some("lint") => lint(),
        _ => {
            eprintln!("usage: harness-call evo <trace|graph|lint> [args]");
            2
        }
    }
}

// --limit 归一:两 token(`--limit N`,SKILL 文档形)/ 融合形 `--limitN` /
// 裸数字位置形都收。入参是 trace 子命令的剩余参数(args[1..],首项是文件)。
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

pub fn is_within_pub(path: &str, dir: &str) -> bool {
    is_within(path, dir)
}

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

// ── trace:per-file 修改意图轨迹(自省流程的量化数据源)──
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
        let is_user = j.get("type").and_then(|t| t.as_str()) == Some("user");
        if is_user {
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
        // assistant 面:thinking 更新意图;tool_use 收事件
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
    files.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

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

// ── graph:事实源 → 派生物边表(项目自持 .claude/evo.json)──
// health:src 比 dst 新 = STALE(改了事实源,派生物没回看)。
// deps <路径>:反查"改这个文件,哪些面要同步"。
fn graph(mode: Option<&str>, target: Option<&str>) -> i32 {
    let cfg = PathBuf::from(".claude/evo.json");
    let edges = load_edges(&cfg);
    if edges.is_empty() {
        eprintln!("evo graph: 无边表(.claude/evo.json 未配置或空)——graph 面未启用,不算失败");
        return 0;
    }
    match mode.unwrap_or("health") {
        "deps" => {
            let Some(t) = target else {
                eprintln!("usage: harness-call evo graph deps <路径>");
                return 2;
            };
            let t = t.replace('\\', "/");
            for (src, dst, why) in &edges {
                if is_within(&t, src) || is_within(src, &t) {
                    println!("  改 {src} → 回看 {dst}({why})");
                }
            }
            0
        }
        _ => {
            let mut stale = 0;
            println!("graph health: {} 条边", edges.len());
            for (src, dst, why) in &edges {
                let s = mtime_of(Path::new(src));
                let d = mtime_of(Path::new(dst));
                let mark = if s > d { "STALE" } else { "ok" };
                if s > d {
                    stale += 1;
                }
                println!("  [{mark}] {src} → {dst}({why})");
            }
            if stale > 0 {
                println!("STALE ×{stale}:事实源比派生物新,回看或带裁定归档");
                1
            } else {
                println!("全图 ok");
                0
            }
        }
    }
}

type Edge = (String, String, String);

// 路径段边界前缀:dir 是 path 的祖先(或相等)。"src" 不算 "srcX" 的祖先
fn is_within(path: &str, dir: &str) -> bool {
    (path == dir)
        || (path.starts_with(dir)
            && path.as_bytes().get(dir.len()) == Some(&b'/'))
}

fn load_edges(cfg: &Path) -> Vec<Edge> {
    let Some(j) = crate::util::read_json(cfg) else { return vec![] };
    let Some(arr) = j.get("edges").and_then(|e| e.as_array()) else { return vec![] };
    arr.iter()
        .filter_map(|e| {
            Some((
                e.get("src")?.as_str()?.to_string(),
                e.get("dst")?.as_str()?.to_string(),
                e.get("why").and_then(|w| w.as_str()).unwrap_or("").to_string(),
            ))
        })
        .collect()
}

fn mtime_of(p: &Path) -> u128 {
    let meta = match std::fs::metadata(p) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    let base = meta
        .modified()
        .ok()
        .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0);
    if !meta.is_dir() {
        return base;
    }
    // 目录取递归最新
    let mut newest = base;
    if let Ok(es) = std::fs::read_dir(p) {
        for e in es.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n == ".git" || n == "node_modules" || n == "target" {
                continue;
            }
            let m = mtime_of(&e.path());
            if m > newest {
                newest = m;
            }
        }
    }
    newest
}

// ── lint:标准四查(资产一致性;项目通用,不硬编码项目检查项)──
//   1. skills 面:每个 .claude/skills/*/ 有 SKILL.md 且带 name/description 头
//   2. sessions 索引:INDEX.md 行指向存在的 jsonl;孤儿 jsonl 点名
//   3. memory 指针:MEMORY.md 的 md 链接可解析
//   4. evo 配置:边表 src/dst 路径存在(缺只警不算红)
fn lint() -> i32 {
    let mut findings: Vec<String> = Vec::new();

    // 1. skills
    if let Ok(es) = std::fs::read_dir(".claude/skills") {
        for e in es.flatten() {
            if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            let skill = e.path().join("SKILL.md");
            match std::fs::read_to_string(&skill) {
                Err(_) => findings.push(format!("skills: {name}/ 缺 SKILL.md")),
                Ok(body) => {
                    if !body.contains("name:") {
                        findings.push(format!("skills: {name}/SKILL.md 头缺 name:"));
                    }
                    if !body.contains("description:") {
                        findings.push(format!("skills: {name}/SKILL.md 头缺 description:"));
                    }
                }
            }
        }
    }

    // 2. sessions INDEX ↔ jsonl 对账
    let sess_dir = Path::new(".claude/sessions");
    if sess_dir.is_dir() {
        let mut indexed: Vec<String> = Vec::new();
        if let Ok(idx) = std::fs::read_to_string(sess_dir.join("INDEX.md")) {
            for row in idx.lines().filter(|l| l.starts_with('|')) {
                let id = row.split('|').nth(2).map(|s| s.trim().to_string()).unwrap_or_default();
                if id.chars().next().map(|c| c.is_ascii_hexdigit()).unwrap_or(false) {
                    let f = sess_dir.join(format!("{id}.jsonl"));
                    if !f.is_file() {
                        findings.push(format!("sessions: INDEX 行 {id} 无对应 jsonl"));
                    }
                    indexed.push(id);
                }
            }
        }
        if let Ok(es) = std::fs::read_dir(sess_dir) {
            for e in es.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if let Some(id) = n.strip_suffix(".jsonl") {
                    if !indexed.iter().any(|i| i == id) {
                        findings.push(format!("sessions: 孤儿归档 {id}.jsonl(补漏归档后未入 INDEX)"));
                    }
                }
            }
        }
    }

    // 3. memory 指针:](target) 截到首个 ')' 为止,容忍行尾说明文字;http(s) 外链不查
    if let Ok(mem) = std::fs::read_to_string(".claude/memory/MEMORY.md") {
        for line in mem.lines() {
            if let Some(open) = line.find("](") {
                if let Some(target) = line[open + 2..].split(')').next() {
                    if !target.is_empty()
                        && !target.starts_with("http://")
                        && !target.starts_with("https://")
                        && !Path::new(".claude/memory").join(target).is_file()
                    {
                        findings.push(format!("memory: MEMORY.md 指针 {target} 不存在"));
                    }
                }
            }
        }
    }

    // 4. evo 边表路径存在(警不算红)
    for (src, dst, _) in load_edges(Path::new(".claude/evo.json")) {
        if !Path::new(&src).exists() {
            eprintln!("  warn: 边表 src 不存在: {src}");
        }
        if !Path::new(&dst).exists() {
            eprintln!("  warn: 边表 dst 不存在: {dst}");
        }
    }

    if findings.is_empty() {
        println!("evo lint: 4 面全绿(skills/sessions/memory/evo)");
        0
    } else {
        println!("evo lint: {} 项发现", findings.len());
        for f in &findings {
            println!("  - {f}");
        }
        1
    }
}
