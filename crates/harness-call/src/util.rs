// 通用工具:stdin JSON 读取、home、项目根定位。
use std::io::Read;

/// 读 stdin 全文;失败(无输入)返回 None——statusline 渲染缺输入时静默退出。
pub fn read_stdin() -> Option<String> {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).ok()?;
    if s.trim().is_empty() {
        None
    } else {
        Some(s)
    }
}

pub fn home() -> std::path::PathBuf {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
}

/// 项目根:从 cwd 向上找 .git;找不到退 cwd 本身。
pub fn project_root(cwd: &str) -> Option<std::path::PathBuf> {
    let mut p = std::path::PathBuf::from(cwd);
    loop {
        if p.join(".git").exists() {
            return Some(p);
        }
        if !p.pop() {
            return None;
        }
    }
}

/// 词边界命中:命令里出现完整词(前导是行首/空格/非词字符)。
/// "pythons" 不命中 "python","uv run" 命中 "uv"。
pub fn has_word(cmd: &str, word: &str) -> bool {
    let bytes = cmd.as_bytes();
    let w = word.as_bytes();
    if w.is_empty() || bytes.len() < w.len() {
        return false;
    }
    let mut i = 0;
    while i + w.len() <= bytes.len() {
        if &bytes[i..i + w.len()] == w {
            let before_ok = i == 0 || !is_word_byte(bytes[i - 1]);
            let after = i + w.len();
            let after_ok = after >= bytes.len() || !is_word_byte(bytes[after]);
            if before_ok && after_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.' || b == b'/' || b == b':'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_boundary() {
        assert!(has_word("python script.py", "python"));
        assert!(has_word("cd x && pytest -q", "pytest"));
        assert!(!has_word("pythons --help", "python"));
        assert!(!has_word("ls", "python"));
        assert!(has_word("uv run pytest", "uv"));
        assert!(!has_word("uvtool x", "uv"));
    }

    #[test]
    fn win_path_detect() {
        // X:\ 形的 Windows 路径(bash 会 mangle 或转义出问题)
        let cmd = "cat D:\\repos\\x\\f.rs";
        let b = cmd.as_bytes();
        assert!(b.windows(3).any(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && w[2] == b'\\'));
        let cmd2 = "cat /d/repos/x/f.rs";
        let b2 = cmd2.as_bytes();
        assert!(!b2.windows(3).any(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && w[2] == b'\\'));
    }
}
