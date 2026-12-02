use std::path::PathBuf;
use std::path::Path;

// graph:事实源 → 派生物边表(项目自持 .claude/evo.json,进 git)。
// health:src 比 dst 新 = STALE(改了事实源,派生物没回看)。deps <路径>:反查。
// health:src 比 dst 新 = STALE(改了事实源,派生物没回看)。
// deps <路径>:反查"改这个文件,哪些面要同步"。
pub(super) fn graph_entry(mode: Option<&str>, target: Option<&str>) -> i32 {
    graph(mode, target)
}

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
pub fn is_within(path: &str, dir: &str) -> bool {
    (path == dir)
        || (path.starts_with(dir)
            && path.as_bytes().get(dir.len()) == Some(&b'/'))
}

pub(super) fn load_edges(cfg: &Path) -> Vec<Edge> {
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

