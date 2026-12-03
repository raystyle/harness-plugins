// 共用底座:家目录/临时目录/JSON 读取/缓存年龄/显示拼接。
// 家目录取 USERPROFILE 优先:Git Bash 下 HOME=/c/Users/... 是 MSYS 形路径,
// Rust std::fs 不认;USERPROFILE 恒为 Windows 形。
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn tmp() -> PathBuf {
    std::env::temp_dir()
}

pub fn read_json(p: &Path) -> Option<Value> {
    let s = std::fs::read_to_string(p).ok()?;
    serde_json::from_str(&s).ok()
}

/// 项目根定位:从 cwd 向上找标记(.git 或 .claude),到根无果 = None。
/// $HOME 本身不是项目($HOME/.claude 是用户级配置非项目标记,上溯撞到要跳过)。
/// 操作数据只落项目态;定位失败必须原子暴露(零写入 + 上屏),绝不静默落别处(ADR-0006)。
pub fn project_root(cwd: &str) -> Option<PathBuf> {
    if cwd.is_empty() {
        return None;
    }
    let home = home();
    let mut dir = PathBuf::from(cwd);
    loop {
        if dir != home && (dir.join(".git").exists() || dir.join(".claude").exists()) {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

pub fn file_age_secs(p: &Path) -> Option<u64> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let m = std::fs::metadata(p).ok()?.modified().ok()?;
    let m = m.duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(now.saturating_sub(m))
}

// BTreeSet -> "a · b"(与原 bash sort -u + tr 拼接等价)
pub fn join_dots(set: &BTreeSet<String>) -> String {
    let v: Vec<&str> = set.iter().map(|s| s.as_str()).collect();
    v.join(" · ")
}

// FNV-1a,tag 缓存文件名里嵌 cwd 指纹用
pub fn fnv8(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}
