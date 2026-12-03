// adr:精简 ADR CLI,纯 sqlite 存储(项目级 .adrs/adr.db 进 git,正文不落 md)。
// 范式参照 joshrotenberg/adrs v0.13(MIT/Apache)的命令面,按 dev 插件
// adr skill 搭配需求裁剪;存储反转:上游 md 文件系,我们单库 sqlite——
// 状态/链接一致性由事务保证,不靠 lint 对账多个文件。
// 命令面(harness-call adr <子命令>):
//   init                          建库建表
//   new <title> [--status S]      新建(编号递增不回收),输出编号
//   list [--status S]             列表
//   show <n>                      正文输出(md 文本,便于阅读/粘贴)
//   edit <n>                      正文经 $EDITOR(缺省 notepad/vi)改后回写
//   search <词>                   标题+正文全文
//   status <n> <new>              改状态(proposed/accepted/rejected/superseded[ by N])
//   link <n> <kind> <m>           双向链接(amends/supersedes/relates,事务)
//   export [--markdown]           全量导出(md 文档流,stdout;归档/人读用)
// 布局:.adrs/adr.db(sqlite,blob-free 文本)、.adrs/ 进 git、运行不写仓外。
use rusqlite::Connection;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("init") => cmd_init(),
        Some("new") => {
            let st = args.iter().position(|a| a == "--status").and_then(|i| args.get(i + 1)).cloned();
            args.get(1).map(|t| cmd_new(t, st.as_deref())).unwrap_or_else(usage)
        }
        Some("list") => {
            let st = args.iter().position(|a| a == "--status").and_then(|i| args.get(i + 1)).cloned();
            cmd_list(st.as_deref())
        }
        Some("show") => args.get(1).map(|n| cmd_show(n)).unwrap_or_else(usage),
        Some("edit") => match (args.get(1), args.get(2)) {
            (Some(n), Some(flag)) if flag == "--body" || flag == "--body-file" => {
                let src = args.get(3).map(String::as_str).unwrap_or("");
                let payload = if flag == "--body-file" {
                    std::fs::read_to_string(src).ok()
                } else {
                    Some(src.to_string())
                };
                match payload {
                    Some(body) if !body.trim().is_empty() => cmd_edit_body(n, &body),
                    _ => {
                        eprintln!("adr: --body/--body-file 载荷为空或文件不可读");
                        2
                    }
                }
            }
            (Some(n), None) => cmd_edit_interactive(n),
            _ => usage(),
        },
        Some("search") => args.get(1).map(|t| cmd_search(t)).unwrap_or_else(usage),
        Some("status") => match (args.get(1), args.get(2)) {
            (Some(n), Some(s)) => cmd_status(n, s),
            _ => usage(),
        },
        Some("link") => match (args.get(1), args.get(2), args.get(3)) {
            (Some(a), Some(kind), Some(b)) => cmd_link(a, kind, b),
            _ => usage(),
        },
        Some("export") => cmd_export(),
        _ => usage(),
    }
}

fn usage() -> i32 {
    eprintln!("usage: harness-call adr <init|new|list|show|edit|search|status|link|export> [args]");
    2
}

const DB: &str = ".adrs/adr.db";
const STATUSES: [&str; 4] = ["proposed", "accepted", "rejected", "superseded"];

fn db() -> Option<Connection> {
    if !Path::exists(Path::new(DB)) && !args_is_init() {
        eprintln!("adr: 未初始化(先 harness-call adr init)");
        return None;
    }
    let _ = std::fs::create_dir_all(".adrs");
    let conn = Connection::open(DB).ok()?;
    conn.pragma_update(None, "journal_mode", "WAL").ok();
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS adr (
            number    INTEGER PRIMARY KEY,
            title     TEXT NOT NULL,
            date      TEXT NOT NULL,
            status    TEXT NOT NULL,
            body_md   TEXT NOT NULL,
            updated   TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS link (
            from_id INTEGER NOT NULL REFERENCES adr(number),
            kind    TEXT NOT NULL,
            to_id   INTEGER NOT NULL REFERENCES adr(number),
            PRIMARY KEY (from_id, kind, to_id)
        );
        CREATE INDEX IF NOT EXISTS idx_link_to ON link(to_id);",
    )
    .ok()?;
    Some(conn)
}

fn args_is_init() -> bool {
    std::env::args().nth(2).as_deref() == Some("init")
}

fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = secs / 86400;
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

fn render(n: u32, title: &str, date: &str, status: &str, body: &str, links: &[(u32, String, u32)]) -> String {
    let mut out = format!("# ADR-{n:04}:{title}\n\n状态: {status}\n日期: {date}\n");
    if !links.is_empty() {
        let rel: Vec<String> = links.iter().map(|(_, k, t)| format!("{k} ADR-{t:04}")).collect();
        out.push_str(&format!("关联: {}\n", rel.join("、")));
    }
    out.push_str(&format!("\n{body}\n"));
    out
}

fn cmd_init() -> i32 {
    match db() {
        Some(_) => {
            println!("adr: {DB} 就绪(sqlite 单源,进 git;.adrs/ 目录)");
            0
        }
        None => {
            eprintln!("adr: 建库失败 {DB}");
            1
        }
    }
}

fn cmd_new(title: &str, status: Option<&str>) -> i32 {
    let status = status.unwrap_or("proposed");
    if !STATUSES.contains(&status) {
        eprintln!("adr: 非法状态 {status}(proposed/accepted/rejected/superseded)");
        return 2;
    }
    let Some(conn) = db() else { return 1 };
    let n: u32 = conn
        .query_row("SELECT COALESCE(MAX(number), 0) + 1 FROM adr", [], |r| r.get(0))
        .unwrap_or(1);
    let date = today();
    let body = "## 背景\n\n为什么现在要决。\n\n## 决策\n\n我们决定……(陈述句,可执行)\n\n## 备选方案\n\n考虑过什么、为什么没选。\n\n## 后果\n\n收益与代价,后续义务。";
    match conn.execute(
        "INSERT INTO adr (number, title, date, status, body_md, updated) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![n, title, date, status, body, date],
    ) {
        Ok(_) => {
            println!("{n}");
            0
        }
        Err(e) => {
            eprintln!("adr: 插入失败 {e}");
            1
        }
    }
}

fn cmd_list(status: Option<&str>) -> i32 {
    let Some(conn) = db() else { return 1 };
    let (sql, params): (String, Vec<String>) = match status {
        Some(s) if !s.is_empty() => (
            "SELECT number, title, date, status FROM adr WHERE status LIKE ?1 ORDER BY number".into(),
            vec![format!("%{s}%")],
        ),
        _ => ("SELECT number, title, date, status FROM adr ORDER BY number".into(), vec![]),
    };
    let mut stmt = match conn.prepare(&sql) {
        Ok(s) => s,
        Err(_) => return 1,
    };
    let rows = match stmt.query_map(rusqlite::params_from_iter(params.iter()), |r| {
        Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
    }) {
        Ok(rows) => rows,
        Err(_) => return 1,
    };
    let mut any = false;
    for row in rows.flatten() {
        let (n, title, date, st) = row;
        println!("{n:04}  {st:14}  {date}  {title}");
        any = true;
    }
    if !any {
        println!("(无记录)");
    }
    0
}

fn cmd_show(n: &str) -> i32 {
    let Ok(n) = n.parse::<u32>() else { return 2 };
    let Some(conn) = db() else { return 1 };
    let row = conn.query_row(
        "SELECT number, title, date, status, body_md FROM adr WHERE number = ?1",
        [n],
        |r| {
            Ok((
                r.get::<_, u32>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        },
    );
    let Ok((num, title, date, status, body)) = row else {
        eprintln!("adr: ADR-{n:04} 不存在");
        return 1;
    };
    let links = adr_links(&conn, n);
    print!("{}", render(num, &title, &date, &status, &body, &links));
    0
}

fn adr_links(conn: &Connection, n: u32) -> Vec<(u32, String, u32)> {
    let mut stmt = match conn.prepare("SELECT from_id, kind, to_id FROM link WHERE from_id = ?1 ORDER BY to_id") {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = match stmt.query_map([n], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?, r.get::<_, u32>(2)?))) {
        Ok(rows) => rows,
        Err(_) => return vec![],
    };
    rows.flatten().collect()
}

// 非交互形:正文直传或文件读入(脚本/skill 用;交互编辑器在后台无 TTY 会挂死)
fn cmd_edit_body(n: &str, body: &str) -> i32 {
    let Ok(n) = n.parse::<u32>() else { return 2 };
    let Some(conn) = db() else { return 1 };
    let exists: bool = conn
        .query_row("SELECT COUNT(*) FROM adr WHERE number = ?1", [n], |r| r.get::<_, i64>(0))
        .map(|c| c > 0)
        .unwrap_or(false);
    if !exists {
        eprintln!("adr: ADR-{n:04} 不存在");
        return 1;
    }
    match conn.execute(
        "UPDATE adr SET body_md = ?1, updated = ?2 WHERE number = ?3",
        rusqlite::params![body, today(), n],
    ) {
        Ok(_) => {
            println!("ADR-{n:04} 已更新");
            0
        }
        Err(e) => {
            eprintln!("adr: 回写失败 {e}");
            1
        }
    }
}

// 交互形:临时文件 + EDITOR(缺省 vi,Windows 退 notepad)
fn cmd_edit_interactive(n: &str) -> i32 {
    let Ok(n) = n.parse::<u32>() else { return 2 };
    let Some(conn) = db() else { return 1 };
    let body: String = match conn.query_row("SELECT body_md FROM adr WHERE number = ?1", [n], |r| r.get(0)) {
        Ok(b) => b,
        Err(_) => {
            eprintln!("adr: ADR-{n:04} 不存在");
            return 1;
        }
    };
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".into());
    let tmp = std::env::temp_dir().join(format!("adr-{n}-edit.md"));
    if std::fs::write(&tmp, &body).is_err() {
        return 1;
    }
    let status = std::process::Command::new(if cfg!(windows) && editor == "vi" { "notepad" } else { editor.as_str() })
        .arg(&tmp)
        .status();
    match status {
        Ok(s) if s.success() => {
            let edited = std::fs::read_to_string(&tmp).unwrap_or(body);
            let _ = std::fs::remove_file(&tmp);
            let updated = today();
            match conn.execute(
                "UPDATE adr SET body_md = ?1, updated = ?2 WHERE number = ?3",
                rusqlite::params![edited, updated, n],
            ) {
                Ok(_) => {
                    println!("ADR-{n:04} 已更新");
                    0
                }
                Err(e) => {
                    eprintln!("adr: 回写失败 {e}");
                    1
                }
            }
        }
        _ => {
            eprintln!("adr: 编辑器退出非零,不回写");
            1
        }
    }
}

fn cmd_search(term: &str) -> i32 {
    let Some(conn) = db() else { return 1 };
    let like = format!("%{term}%");
    let mut stmt = match conn.prepare(
        "SELECT number, title, status FROM adr WHERE title LIKE ?1 OR body_md LIKE ?1 ORDER BY number",
    ) {
        Ok(s) => s,
        Err(_) => return 1,
    };
    let rows = match stmt.query_map([&like], |r| {
        Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
    }) {
        Ok(rows) => rows,
        Err(_) => return 1,
    };
    for row in rows.flatten() {
        let (n, title, st) = row;
        println!("{n:04}  {st:14}  {title}");
    }
    0
}

fn cmd_status(n: &str, new: &str) -> i32 {
    let Ok(n) = n.parse::<u32>() else { return 2 };
    let head = new.split_whitespace().next().unwrap_or(new);
    if !STATUSES.contains(&head) {
        eprintln!("adr: 非法状态 {new}(proposed/accepted/rejected/superseded[ by N])");
        return 2;
    }
    let Some(conn) = db() else { return 1 };
    match conn.execute(
        "UPDATE adr SET status = ?1, updated = ?2 WHERE number = ?3",
        rusqlite::params![new, today(), n],
    ) {
        Ok(0) => {
            eprintln!("adr: ADR-{n:04} 不存在");
            1
        }
        Ok(_) => {
            println!("ADR-{n:04} → {new}");
            0
        }
        Err(e) => {
            eprintln!("adr: {e}");
            1
        }
    }
}

fn cmd_link(a: &str, kind: &str, b: &str) -> i32 {
    let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) else { return 2 };
    if !matches!(kind, "amends" | "supersedes" | "relates") {
        eprintln!("adr: 链接类 {kind} 非法(amends/supersedes/relates)");
        return 2;
    }
    let Some(conn) = db() else { return 1 };
    // 存在性 + 事务:双向一起成或一起败
    let exists = |id: u32| -> bool {
        conn.query_row("SELECT 1 FROM adr WHERE number = ?1", [id], |_| Ok(())).is_ok()
    };
    if !exists(a) || !exists(b) {
        eprintln!("adr: ADR-{a:04} 或 ADR-{b:04} 不存在");
        return 1;
    }
    let rev = match kind {
        "amends" => "amended-by",
        "supersedes" => "superseded-by",
        _ => "relates",
    };
    let tx = conn.unchecked_transaction();
    let Ok(tx) = tx else { return 1 };
    let r1 = tx.execute(
        "INSERT OR IGNORE INTO link (from_id, kind, to_id) VALUES (?1, ?2, ?3)",
        rusqlite::params![a, kind, b],
    );
    let r2 = tx.execute(
        "INSERT OR IGNORE INTO link (from_id, kind, to_id) VALUES (?1, ?2, ?3)",
        rusqlite::params![b, rev, a],
    );
    match (r1, r2) {
        (Ok(_), Ok(_)) => {
            let _ = tx.commit();
            println!("link: ADR-{a:04} {kind} ADR-{b:04}(双向,事务提交)");
            0
        }
        (e1, e2) => {
            let _ = tx.rollback();
            eprintln!("adr: 链接失败 {e1:?}/{e2:?}(已回滚)");
            1
        }
    }
}

fn cmd_export() -> i32 {
    let Some(conn) = db() else { return 1 };
    let mut stmt = match conn.prepare("SELECT number, title, date, status, body_md FROM adr ORDER BY number") {
        Ok(s) => s,
        Err(_) => return 1,
    };
    let rows = match stmt.query_map([], |r| {
        Ok((
            r.get::<_, u32>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
        ))
    }) {
        Ok(rows) => rows,
        Err(_) => return 1,
    };
    for row in rows.flatten() {
        let (n, title, date, status, body) = row;
        let links = adr_links(&conn, n);
        println!("{}", render(n, &title, &date, &status, &body, &links));
        println!("---");
    }
    0
}

#[cfg(test)]
mod tests {
    #[test]
    fn today_shape() {
        let t = super::today();
        assert_eq!(t.len(), 10);
        assert!(t.starts_with("20"));
    }
}
