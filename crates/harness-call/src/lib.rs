// 单元测试面(harness-call 二进制 crate,test 目标挂 lib 壳):
// describe 解析 / 版本号语义排序 / branch 头解析 三个纯函数把门。
pub mod evo;
pub mod flow;
pub mod gitinfo;
pub mod hookctl;
pub mod hooksline;
pub mod input;
pub mod release;
pub mod runlog;
pub mod services;
pub mod telemetry;
pub mod util;

#[cfg(test)]
mod tests {
    use crate::evo::trace::{limit_arg, parse_limit};
    use crate::gitinfo::{parse_branch_header, parse_describe_pub as parse_describe};
    use crate::hookctl::wants_venv;
    use crate::services::version_key;

    #[test]
    fn describe_exact_tag() {
        assert_eq!(parse_describe("v0.2.3"), Some("v0.2.3".to_string()));
    }

    #[test]
    fn describe_behind_tag() {
        assert_eq!(parse_describe("v0.2.3-4-g1a2b3c4"), Some("v0.2.3+4".to_string()));
    }

    #[test]
    fn describe_hyphenated_tag() {
        // tag 名含连字符:无 -N-g<hex> 后缀匹配 → 整体即 tag
        assert_eq!(parse_describe("v0.2.3-rc1"), Some("v0.2.3-rc1".to_string()));
    }

    #[test]
    fn describe_empty() {
        assert_eq!(parse_describe(""), None);
    }

    #[test]
    fn version_ordering() {
        assert!(version_key("0.2.10") > version_key("0.2.9"));
        assert!(version_key("0.3.0") > version_key("0.2.99"));
        assert!(version_key("1.0.0") > version_key("0.9.9"));
    }

    #[test]
    fn branch_header() {
        assert_eq!(parse_branch_header("main...origin/main [ahead 1]"), "main");
        assert_eq!(parse_branch_header("main"), "main");
        assert_eq!(parse_branch_header("No commits yet on main"), "main");
        assert_eq!(parse_branch_header("HEAD (no branch)"), "HEAD");
    }

    #[test]
    fn venv_detection() {
        // 测试目录无 hints.json(真源在 plugins/config/)——注入仓内配置路径
        std::env::set_var(
            "CLAUDE_PLUGIN_ROOT",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../plugins/config"),
        );
        assert!(wants_venv("python script.py"));
        assert!(wants_venv("pip install foo"));
        assert!(wants_venv("cd x && pytest -q"));
        assert!(!wants_venv("uv run pytest"));
        assert!(!wants_venv("pythons --help")); // 词边界:pythons 不匹配 python
        assert!(!wants_venv("ls"));
    }

    // ── evo trace --limit:两 token / 融合形 / 位置形(判例:两 token 曾被静默忽略)──
    #[test]
    fn trace_limit_two_token() {
        let args: Vec<String> = ["x.jsonl", "--limit", "2"].iter().map(|s| s.to_string()).collect();
        assert_eq!(limit_arg(&args), Some("2".to_string()));
        assert_eq!(parse_limit(limit_arg(&args).as_deref()), Some(2));
    }

    #[test]
    fn trace_limit_fused() {
        let args: Vec<String> = ["x.jsonl", "--limit2"].iter().map(|s| s.to_string()).collect();
        assert_eq!(parse_limit(limit_arg(&args).as_deref()), Some(2));
    }

    #[test]
    fn trace_limit_bare_positional() {
        let args: Vec<String> = ["x.jsonl", "3"].iter().map(|s| s.to_string()).collect();
        assert_eq!(parse_limit(limit_arg(&args).as_deref()), Some(3));
    }

    #[test]
    fn trace_limit_default() {
        let args: Vec<String> = vec!["x.jsonl".to_string()];
        assert_eq!(limit_arg(&args), None);
        assert_eq!(parse_limit(None), None);
    }

    #[test]
    fn trace_limit_non_numeric() {
        assert_eq!(parse_limit(Some("abc")), None);
        assert_eq!(parse_limit(Some("--limit")), None);
    }

    #[test]
    fn ts_hms_shape() {
        // 非法/缺省时间戳不 panic,回 "-"
        assert_eq!(crate::evo::trace::ts_hms_for(""), "-");
        assert_eq!(crate::evo::trace::ts_hms_for("short"), "-");
        assert_eq!(crate::evo::trace::ts_hms_for("2026-12-02T06:46:05.123Z"), "06:46:05");
    }

    #[test]
    fn graph_deps_boundary() {
        // 裸前缀不误命中:"src" 不是 "srcX" 的祖先
        assert!(crate::evo::graph::is_within("plugins/config/statusline/src", "plugins/config/statusline/src"));
        assert!(crate::evo::graph::is_within("plugins/config/statusline/src/evo.rs", "plugins/config/statusline/src"));
        assert!(!crate::evo::graph::is_within("plugins/config/statusline/srcX", "plugins/config/statusline/src"));
        assert!(!crate::evo::graph::is_within("plugins/config/statusline/sr", "plugins/config/statusline/src"));
    }
}
