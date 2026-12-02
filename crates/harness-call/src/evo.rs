// evo 面统工具门面:trace(意图轨迹)/ graph(事实→派生边健康)/ lint(资产一致性 + relations + alint)。
// 0.3.10 起按面分库:trace.rs / graph.rs / lint.rs。
// 入口:`harness-call evo <trace|graph|lint> [args]`,退出码 0=绿 / 1=有发现,
// trace 读失败 1(分析本身不设门)。
/// 直达入口(main.rs 摊平后):harness-call trace ...
pub fn run_trace(args: &[String]) -> i32 {
    let file = args.first();
    match file.map(|f| trace::trace(f, trace::limit_arg(args).as_deref())) {
        Some(Ok(())) => 0,
        Some(Err(e)) => {
            eprintln!("trace: {e}");
            1
        }
        None => {
            eprintln!("usage: harness-call trace <session.jsonl> [--limit N]");
            2
        }
    }
}

/// 直达入口:harness-call graph [health|deps <路径>]
pub fn run_graph(args: &[String]) -> i32 {
    graph::graph_entry(args.first().map(String::as_str), args.get(1).map(String::as_str))
}

/// 直达入口:harness-call lint(六面把门)
pub fn run_lint() -> i32 {
    lint::lint_entry()
}

pub fn run(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("trace") => {
            let file = args.get(1);
            match file.map(|f| trace::trace(f, trace::limit_arg(&args[1..]).as_deref())) {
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
        Some("graph") => graph::graph_entry(args.get(1).map(String::as_str), args.get(2).map(String::as_str)),
        Some("lint") => lint::lint_entry(),
        _ => {
            eprintln!("usage: harness-call evo <trace|graph|lint> [args]");
            2
        }
    }
}

pub(crate) mod graph;
pub(crate) mod lint;
pub(crate) mod relations;
pub(crate) mod trace;
