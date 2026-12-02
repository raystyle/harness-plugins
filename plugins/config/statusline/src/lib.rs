// 单元测试面(harness-call 二进制 crate,test 目标挂 lib 壳):
// describe 解析 / 版本号语义排序 / branch 头解析 三个纯函数把门。
pub mod evo;
pub mod gitinfo;
pub mod hookctl;
pub mod hooksline;
pub mod input;
pub mod runlog;
pub mod services;
pub mod util;

#[cfg(test)]
mod tests {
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
        assert!(wants_venv("python script.py"));
        assert!(wants_venv("pip install foo"));
        assert!(wants_venv("cd x && pytest -q"));
        assert!(!wants_venv("uv run pytest"));
        assert!(!wants_venv("pythons --help")); // 词边界:pythons 不匹配 python
        assert!(!wants_venv("ls"));
    }
}
