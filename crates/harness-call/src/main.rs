// harness-call — statusline 渲染 + hook 派发,单二进制,fail-open。
mod gitinfo;
mod hooks;
mod statusline;
mod util;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("help") | Some("--help") | Some("-h") => {
            print!("{}", help_text());
            std::process::exit(0);
        }
        Some("version") | Some("--version") | Some("-V") => {
            println!("harness-call {}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }
        Some("hook") => {
            let name = args.get(1).cloned().unwrap_or_default();
            std::process::exit(hooks::run(&name));
        }
        // 未知首参:提示而不是静默回退 statusline(人类敲 CLI 时防误导)
        Some(other) if !other.is_empty() && other != "--" => {
            eprintln!("harness-call: 未知命令 `{other}`\n");
            eprint!("{}", help_text());
            eprintln!("提示:statusline 渲染不需要参数(CC 经 stdin 传入);命令面见上表");
            std::process::exit(2);
        }
        _ => {}
    }
    statusline::render();
}

fn help_text() -> String {
    let mut s = String::new();
    s.push_str("harness-call — statusline 渲染 + hook 派发(单二进制)\n\n");
    s.push_str("用法: harness-call <命令> [参数]\n\n");
    s.push_str("命令:\n");
    s.push_str("  (无参)          statusline 渲染(CC 经 stdin 传 JSON,人类不直接用)\n");
    s.push_str("  hook <name>     hook 派发:bash-fix | tool-hint-post | tool-hint-fail |\n");
    s.push_str("                    tool-hint-edit | runtime-detect\n");
    s.push_str("  version | help\n");
    s
}
