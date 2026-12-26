// git 面信息:branch/tag/工作区计数。子进程调 git,5s 结果缓存走调用方。
use serde_json::Value;
use std::process::Command;

pub struct GitInfo {
    pub branch: String,
    pub tag: Option<String>,
    pub staged: usize,
    pub modified: usize,
    pub untracked: usize,
    pub ahead: Option<usize>,
    pub behind: Option<usize>,
}

pub fn get(cwd: &str) -> Option<GitInfo> {
    if cwd.is_empty() {
        return None;
    }
    // 非仓快速路径:git status 短超时,失败即 None
    let out = Command::new("git")
        .args(["status", "--porcelain", "--branch"])
        .current_dir(cwd)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let mut branch = String::new();
    let mut staged = 0;
    let mut modified = 0;
    let mut untracked = 0;
    let mut ahead = None;
    let mut behind = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            // main...origin/main [ahead 1] → main + ahead/behind
            branch = parse_branch_header(rest);
            (ahead, behind) = parse_ahead_behind(rest);
            continue;
        }
        if line.len() < 2 {
            continue;
        }
        let (x, y) = (line.as_bytes()[0], line.as_bytes()[1]);
        match (x, y) {
            (b'?', b'?') => untracked += 1,
            (b'A', b' ') | (b'M', b' ') | (b'D', b' ') | (b'R', b' ') | (b'C', b' ') => staged += 1,
            (b'M', b'M') | (b'A', b'M') | (b'A', b'D') | (b'D', b'M') => {
                staged += 1;
                modified += 1;
            }
            (_, b'M') | (_, b'D') | (_, b'T') => modified += 1,
            _ => {}
        }
    }
    if branch.is_empty() {
        return None;
    }
    let tag = describe(cwd);
    Some(GitInfo {
        branch,
        tag,
        staged,
        modified,
        untracked,
        ahead,
        behind,
    })
}

/// `[ahead 1, behind 2]` → (Some(1), Some(2));无跟踪段 → (None, None)。
pub fn parse_ahead_behind(s: &str) -> (Option<usize>, Option<usize>) {
    let track = match s.split_once('[') {
        Some((_, rest)) => rest.trim_end_matches(']').trim(),
        None => return (None, None),
    };
    let mut ahead = None;
    let mut behind = None;
    for part in track.split(',') {
        let part = part.trim();
        if let Some(n) = part.strip_prefix("ahead ") {
            if let Ok(v) = n.trim().parse::<usize>() {
                ahead = Some(v);
            }
        } else if let Some(n) = part.strip_prefix("behind ") {
            if let Ok(v) = n.trim().parse::<usize>() {
                behind = Some(v);
            }
        }
    }
    (ahead, behind)
}

/// `git describe --tags`:精确 tag 直接给;"v0.2.3-4-g1a2b3c" → "v0.2.3+4"(落后计数)。
pub fn describe(cwd: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["describe", "--tags"])
        .current_dir(cwd)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_describe_pub(&String::from_utf8_lossy(&out.stdout).trim())
}

pub fn parse_describe_pub(s: &str) -> Option<String> {
    if s.is_empty() {
        return None;
    }
    // v0.2.3-4-g1a2b3c4 → v0.2.3+4
    if let Some((tag, rest)) = s.rsplit_once("-g") {
        let mut parts = rest.split('.');
        let _ = parts.next();
        if let Some((t, behind)) = tag.rsplit_once('-') {
            if let Ok(n) = behind.parse::<u32>() {
                return Some(format!("{t}+{n}"));
            }
        }
        let _ = &mut parts;
        // tag 本身可能无 -N 段:v0.2.3-g1a2b → 直接 tag
        if let Some(t) = tag.strip_suffix(&format!("-g")) {
            return Some(t.to_string());
        }
        return Some(tag.to_string());
    }
    Some(s.to_string())
}

#[allow(dead_code)]
fn unused_json_helper(_v: &Value) {}

#[allow(dead_code)]
pub fn parse_branch_header(s: &str) -> String {
    if let Some(rest) = s.strip_prefix("No commits yet on ") {
        return rest.trim().to_string();
    }
    if s.starts_with("HEAD") {
        return "HEAD".to_string();
    }
    s.split("...")
        .next()
        .unwrap_or(s)
        .split(' ')
        .next()
        .unwrap_or(s)
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describe_exact_tag() {
        assert_eq!(parse_describe_pub("v0.2.3"), Some("v0.2.3".to_string()));
    }

    #[test]
    fn describe_behind_tag() {
        assert_eq!(
            parse_describe_pub("v0.2.3-4-g1a2b3c4"),
            Some("v0.2.3+4".to_string())
        );
    }

    #[test]
    fn describe_hyphenated_tag() {
        // tag 名含连字符:无 -N-g<hex> 后缀匹配 → 整体即 tag
        assert_eq!(
            parse_describe_pub("v0.2.3-rc1"),
            Some("v0.2.3-rc1".to_string())
        );
    }

    #[test]
    fn describe_empty() {
        assert_eq!(parse_describe_pub(""), None);
    }

    #[test]
    fn branch_header() {
        assert_eq!(parse_branch_header("main...origin/main [ahead 1]"), "main");
        assert_eq!(parse_branch_header("main"), "main");
        assert_eq!(parse_branch_header("HEAD (no branch)"), "HEAD");
    }

    #[test]
    fn ahead_behind() {
        assert_eq!(parse_ahead_behind("main...origin/main [ahead 1]"), (Some(1), None));
        assert_eq!(parse_ahead_behind("main...origin/main [behind 2]"), (None, Some(2)));
        assert_eq!(
            parse_ahead_behind("main...origin/main [ahead 1, behind 2]"),
            (Some(1), Some(2))
        );
        assert_eq!(parse_ahead_behind("main...origin/main"), (None, None));
        assert_eq!(parse_ahead_behind("main"), (None, None));
    }
}
