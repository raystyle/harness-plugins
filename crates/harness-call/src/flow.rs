// flow:DAG 状态任务控制(ADR-0005)。先例:langgraph checkpointer(执行状态
// 落盘,可中断可恢复)+ stargraph "rules route transitions, not the LLM"
// (转移由规则裁决,模型只在 runnable 集内选)。流程状态是数据不是记忆。
// 模板:.claude/evo.json flows.<name> = {node: [deps...]}(进 git 项目自持,
// 与 relations 同声明式道);执行状态:.claude/flows.db(本地)。
// 命令面:
//   flow start <name>              开一轮(同名 running 存在时拒绝,防双轮)
//   flow next [run]                可跑节点(deps 全 ok)+ 受阻节点(缺哪个 dep)
//   flow done <run> <node> [note]  记 ok;deps 未齐拒绝 exit 1(乱序/跳步门)
//   flow fail <run> <node> <note>  记失败
//   flow status [run]              全表(node/deps/态/时间)+ 总态
use rusqlite::Connection;

const DB: &str = ".claude/flows.db";

// 旧位 .adrs/flows.db 单向搬迁(新位已存在则以新位为准)
fn migrate() {
    let old = std::path::Path::new(".adrs/flows.db");
    let new = std::path::Path::new(DB);
    if old.is_file() && !new.exists() {
        let _ = std::fs::create_dir_all(new.parent().unwrap());
        let _ = std::fs::rename(old, new);
    }
}

pub fn run(args: &[String]) -> i32 {
    let sp = crate::telemetry::start("flow").attr("args", &args.join(" "));
    let code = match args.first().map(String::as_str) {
        Some("start") => args.get(1).map(|n| cmd_start(n)).unwrap_or_else(usage),
        Some("next") => cmd_next(args.get(1).map(String::as_str)),
        Some("done") | Some("fail") => {
            let ok = args.first().map(String::as_str) == Some("done");
            match (args.get(1), args.get(2)) {
                (Some(run), Some(node)) => {
                    let note = args.iter().skip(3).cloned().collect::<Vec<_>>().join(" ");
                    cmd_mark(run, node, ok, &note)
                }
                _ => usage(),
            }
        }
        Some("status") => cmd_status(args.get(1).map(String::as_str)),
        _ => usage(),
    };
    sp.attr("exit", &code.to_string()).finish();
    code
}

fn usage() -> i32 {
    eprintln!("usage: harness-call flow <start <name>|next [run]|done <run> <node> [note]|fail <run> <node> <note>|status [run]>");
    2
}

fn db() -> Option<Connection> {
    migrate();
    let conn = Connection::open(DB).ok()?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS runs(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            flow TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'running',
            started INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS steps(
            run_id INTEGER NOT NULL,
            node TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending',
            note TEXT DEFAULT '',
            ts INTEGER DEFAULT 0,
            PRIMARY KEY(run_id, node)
        );",
    )
    .ok()?;
    Some(conn)
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// 模板载入:evo.json flows.<name> 两形节点:
//   "node": ["dep1","dep2"]                        —— 纯 deps(数组形)
//   "node": {"deps":["dep1"], "write":["glob"],   —— 对象形:deps + 读写边界
//            "read":["glob"]}
// write glob 之外的文件在流程期被 flow-guard deny(md-guard 同引擎);
// read 是提示面(声明本节点该读什么,flow status 可查)。
fn template(name: &str) -> Option<Vec<(String, Vec<String>, Vec<String>, Vec<String>)>> {
    let cfg = crate::util::read_json(std::path::Path::new(".claude/evo.json"))?;
    let flows = cfg.get("flows")?.as_object()?;
    let nodes = flows.get(name)?.as_object()?;
    let mut out: Vec<(String, Vec<String>, Vec<String>, Vec<String>)> = nodes
        .iter()
        .map(|(k, v)| {
            let (deps, write, read) = match v {
                serde_json::Value::Array(a) => (
                    a.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
                    Vec::new(),
                    Vec::new(),
                ),
                serde_json::Value::Object(o) => (
                    o.get("deps")
                        .and_then(|d| d.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                        .unwrap_or_default(),
                    o.get("write")
                        .and_then(|w| w.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                        .unwrap_or_default(),
                    o.get("read")
                        .and_then(|r| r.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                        .unwrap_or_default(),
                ),
                _ => (Vec::new(), Vec::new(), Vec::new()),
            };
            (k.clone(), deps, write, read)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Some(out)
}

// 纯函数:给定 (node,deps,status) 集,算可跑集与受阻集(缺依赖)。
// 单测锚:乱序/跳步/全绿三态。
fn runnable<'a>(steps: &'a [(String, Vec<String>, String)]) -> (Vec<&'a str>, Vec<(&'a str, Vec<String>)>) {
    let ok = |n: &str| steps.iter().any(|(s, _, st)| s == n && st == "ok");
    let mut can = Vec::new();
    let mut blocked = Vec::new();
    for (node, deps, st) in steps {
        if st != "pending" {
            continue;
        }
        let missing: Vec<String> = deps.iter().filter(|d| !ok(d)).cloned().collect();
        if missing.is_empty() {
            can.push(node.as_str());
        } else {
            blocked.push((node.as_str(), missing));
        }
    }
    (can, blocked)
}

fn cmd_start(name: &str) -> i32 {
    let Some(tpl) = template(name) else {
        eprintln!("flow: evo.json 无 flows.{name} 模板(声明形:flows.<name> = {{node: [deps...]}})");
        return 2;
    };
    // 模板自洽性:dep 必须是同模板节点,防声明 typo 静默死锁
    let names: Vec<&str> = tpl.iter().map(|(n, _, _, _)| n.as_str()).collect();
    for (n, deps, _, _) in &tpl {
        for d in deps {
            if !names.contains(&d.as_str()) {
                eprintln!("flow: 节点 {n} 的 dep {d} 不在模板内(声明 typo?)");
                return 2;
            }
        }
    }
    let Some(conn) = db() else {
        eprintln!("flow: {DB} 打不开");
        return 1;
    };
    let active: Option<i64> = conn
        .query_row(
            "SELECT id FROM runs WHERE flow = ?1 AND status = 'running' ORDER BY id DESC LIMIT 1",
            [name],
            |r| r.get(0),
        )
        .ok();
    if let Some(id) = active {
        eprintln!("flow: {name} 已有进行中 run #{id}(先完成:flow status {id};防双轮)");
        return 1;
    }
    conn.execute("INSERT INTO runs(flow, started) VALUES(?1, ?2)", rusqlite::params![name, now()])
        .ok();
    let id: i64 = conn.last_insert_rowid();
    for (n, _, _, _) in &tpl {
        let _ = conn.execute(
            "INSERT INTO steps(run_id, node) VALUES(?1, ?2)",
            rusqlite::params![id, n],
        );
    }
    println!("flow: {name} run #{id} 开轮({} 节点)", tpl.len());
    print_next(&conn, id);
    0
}

fn load_steps(conn: &Connection, run: i64) -> Vec<(String, Vec<String>, String)> {
    // 依赖从模板取(声明源),状态从库取(执行源)
    let flow: String = conn
        .query_row("SELECT flow FROM runs WHERE id = ?1", [run], |r| r.get(0))
        .unwrap_or_default();
    let Some(tpl) = template(&flow) else { return vec![] };
    let mut stmt = match conn.prepare("SELECT node, status FROM steps WHERE run_id = ?1") {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let st: Vec<(String, String)> = stmt
        .query_map([run], |r| Ok((r.get(0)?, r.get(1)?)))
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default();
    tpl.into_iter()
        .map(|(n, deps, _, _)| {
            let status = st.iter().find(|(s, _)| *s == n).map(|(_, x)| x.clone()).unwrap_or_else(|| "pending".into());
            (n, deps, status)
        })
        .collect()
}

fn print_next(conn: &Connection, run: i64) {
    let steps = load_steps(conn, run);
    let (can, blocked) = runnable(&steps);
    if !can.is_empty() {
        println!("可跑:{}", can.join(", "));
    }
    for (n, missing) in &blocked {
        println!("受阻:{n}(缺 {})", missing.join(","));
    }
}

fn resolve_run(conn: &Connection, arg: Option<&str>) -> Option<i64> {
    match arg.map(|r| r.parse::<i64>()) {
        Some(Ok(id)) => {
            let n: i64 = conn.query_row("SELECT COUNT(*) FROM runs WHERE id = ?1", [id], |r| r.get(0)).unwrap_or(0);
            if n > 0 { Some(id) } else { None }
        }
        _ => conn
            .query_row("SELECT id FROM runs WHERE status = 'running' ORDER BY id DESC LIMIT 1", [], |r| r.get(0))
            .ok(),
    }
}

fn cmd_next(arg: Option<&str>) -> i32 {
    let Some(conn) = db() else { return 1 };
    let Some(run) = resolve_run(&conn, arg) else {
        eprintln!("flow: 无此 run,且无进行中 run(flow start <name> 先开轮)");
        return 1;
    };
    print_next(&conn, run);
    0
}

// flow-guard 面:hook 只读视角开库(项目根定位由调用方做),不触发迁移写入
pub(crate) fn open_guard_db(root: &std::path::Path) -> Option<rusqlite::Connection> {
    let db = root.join(".claude/flows.db");
    if !db.is_file() {
        return None;
    }
    rusqlite::Connection::open(db).ok()
}

// 返回 (flow, pending 节点名表, write 并集);无 running/无声明 = None
pub(crate) fn guard_boundary(conn: &rusqlite::Connection, root: &std::path::Path) -> Option<(String, Vec<String>, Vec<String>)> {
    let flow: String = conn
        .query_row(
            "SELECT flow FROM runs WHERE status = 'running' ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .ok()?;
    let run: i64 = conn
        .query_row(
            "SELECT id FROM runs WHERE status = 'running' ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .ok()?;
    let cfg = crate::util::read_json(&root.join(".claude/evo.json"))?;
    let nodes = cfg.get("flows")?.get(&flow)?.as_object()?;
    let mut stmt = conn
        .prepare("SELECT node FROM steps WHERE run_id = ?1 AND status = 'pending'")
        .ok()?;
    let pending: Vec<String> = stmt
        .query_map([run], |r| r.get(0))
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default();
    let mut write: Vec<String> = Vec::new();
    for n in &pending {
        if let Some(o) = nodes.get(n).and_then(|x| x.as_object()) {
            if let Some(ws) = o.get("write").and_then(|w| w.as_array()) {
                write.extend(ws.iter().filter_map(|x| x.as_str().map(String::from)));
            }
        }
    }
    if write.is_empty() {
        return None;
    }
    Some((flow, pending, write))
}

fn cmd_mark(run_s: &str, node: &str, ok: bool, note: &str) -> i32 {
    let Ok(run) = run_s.parse::<i64>() else { return 2 };
    let Some(conn) = db() else { return 1 };
    if resolve_run(&conn, Some(run_s)).is_none() {
        eprintln!("flow: run #{run} 不存在");
        return 1;
    }
    let steps = load_steps(&conn, run);
    let Some((_, deps, st)) = steps.iter().find(|(n, _, _)| n == node) else {
        eprintln!("flow: 节点 {node} 不在 run #{run} 模板内");
        return 1;
    };
    if st != "pending" {
        eprintln!("flow: {node} 已是 {st}(不重复记)");
        return 1;
    }
    let okset = |n: &str| steps.iter().any(|(s, _, x)| s == n && x == "ok");
    let missing: Vec<&str> = deps.iter().filter(|d| !okset(d)).map(String::as_str).collect();
    if ok && !missing.is_empty() {
        // 乱序/跳步门:deps 未齐不许 ok(stargraph:规则裁决转移)
        eprintln!("flow: {node} 依赖未齐(缺 {})——先补前置步", missing.join(","));
        return 1;
    }
    let status = if ok { "ok" } else { "fail" };
    conn.execute(
        "UPDATE steps SET status = ?1, note = ?2, ts = ?3 WHERE run_id = ?4 AND node = ?5",
        rusqlite::params![status, note, now(), run, node],
    )
    .ok();
    println!("flow: run #{run} {node} → {status}");
    // 全绿则收轮;收轮前程序验(harness-call lint)——agent 报完成不算,
    // 门绿才算(先例:spec-kit convergence 程序判定;非收敛轮仓 lint 缺配置时跳过)
    let after = load_steps(&conn, run);
    if after.iter().all(|(_, _, s)| s == "ok") {
        let lint_ok = if std::path::Path::new(".claude/evo.json").is_file() {
            match std::process::Command::new(std::env::current_exe().unwrap_or_default())
                .arg("lint")
                .output()
            {
                Ok(o) => o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("违例") && !String::from_utf8_lossy(&o.stdout).contains("STALE"),
                Err(_) => true, // 引擎自身起不来 = 不拦流程(fail-open 面)
            }
        } else {
            true // 无 evo.json 的仓 = 无门可验
        };
        if !lint_ok {
            println!("flow: run #{run} 全节点 ok 但 lint 未过——先修门再收轮(重跑 flow done 触发复验)");
            return 1;
        }
        let _ = conn.execute("UPDATE runs SET status = 'done' WHERE id = ?1", [run]);
        println!("flow: run #{run} 全绿收轮 ✓(lint 门已验)");
    }
    print_next(&conn, run);
    0
}

fn cmd_status(arg: Option<&str>) -> i32 {
    let Some(conn) = db() else { return 1 };
    let Some(run) = resolve_run(&conn, arg) else {
        // 无进行中:列全部 run 史
        let mut stmt = match conn.prepare("SELECT id, flow, status FROM runs ORDER BY id DESC LIMIT 10") {
            Ok(s) => s,
            Err(_) => return 1,
        };
        let rows: Vec<(i64, String, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map(|rows| rows.flatten().collect())
            .unwrap_or_default();
        for (id, f, s) in rows {
            println!("#{id} {f} {s}");
        }
        return 0;
    };
    let flow: String = conn.query_row("SELECT flow FROM runs WHERE id = ?1", [run], |r| r.get(0)).unwrap_or_default();
    println!("run #{run} flow={flow}");
    for (n, deps, st) in load_steps(&conn, run) {
        println!("  [{st:>7}] {n}(deps: {})", if deps.is_empty() { "-".into() } else { deps.join(",") });
    }
    0
}

#[cfg(test)]
mod tests {
    use super::runnable;

    fn step(n: &str, deps: &[&str], st: &str) -> (String, Vec<String>, String) {
        (
            n.into(),
            deps.iter().map(|s| s.to_string()).collect(),
            st.into(),
        )
    }

    #[test]
    fn runnable_three_states() {
        // 链 a → b → c:初始只 a 可跑
        let steps = vec![step("a", &[], "pending"), step("b", &["a"], "pending"), step("c", &["b"], "pending")];
        let (can, blocked) = runnable(&steps);
        assert_eq!(can, vec!["a"]);
        assert_eq!(blocked.len(), 2);

        // a ok 后 b 可跑,c 仍受阻
        let steps = vec![step("a", &[], "ok"), step("b", &["a"], "pending"), step("c", &["b"], "pending")];
        let (can, blocked) = runnable(&steps);
        assert_eq!(can, vec!["b"]);
        assert_eq!(blocked[0].1, vec!["b".to_string()]);

        // 菱形:a → b,c → d;b ok c pending:d 受阻于 c
        let steps = vec![
            step("a", &[], "ok"),
            step("b", &["a"], "ok"),
            step("c", &["a"], "pending"),
            step("d", &["b", "c"], "pending"),
        ];
        let (can, blocked) = runnable(&steps);
        assert_eq!(can, vec!["c"]);
        assert_eq!(blocked[0].0, "d");
    }
}
