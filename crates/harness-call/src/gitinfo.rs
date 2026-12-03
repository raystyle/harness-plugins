// Git 面:branch/staged/modified/untracked + Tag(git describe 语义)。
// spawn 治理:状态 5s TTL 缓存、tag 1h TTL(按 cwd 指纹分键)——常规渲染
// 零 git 子进程;缓存窗内至多 1 发 `git status`(tag 几乎不触发)。
// 原版 6 发 git(rev-parse branch + status + describe + rev-parse×2 + rev-list)
// 收敛为 status --porcelain=v1 --branch 一发(分支+变更计数同收)+ describe 一发
// (`tag-N-gsha` 后缀自带落后计数,省掉两次 rev-parse 对 SHA 与 rev-list)。
use crate::util::{file_age_secs, fnv8, project_root};
use std::path::Path;
use std::process::Command;

pub struct Git {
    pub branch: String,
    pub staged: i64,
    pub modified: i64,
    pub untracked: i64,
    pub tag: Option<String>,
}

const STATUS_TTL: u64 = 5;
const TAG_TTL: u64 = 3600;

pub fn get(session_id: &str, cwd: &str) -> Option<Git> {
    if cwd.is_empty() || !Path::new(cwd).join(".git").exists() {
        return None;
    }
    let (branch, staged, modified, untracked) = status_cached(session_id, cwd)?;
    let tag = tag_cached(session_id, cwd);
    Some(Git {
        branch,
        staged,
        modified,
        untracked,
        tag,
    })
}

fn status_cached(sid: &str, cwd: &str) -> Option<(String, i64, i64, i64)> {
    // 缓存落项目态 <项目根>/.claude/state/(ADR-0006;定位失败退裸算——
    // 缓存纯加速,git status 本身可跑,不因定位失败毁状态栏)
    let cache = project_root(cwd)
        .map(|r| r.join(".claude/state"))
        .unwrap_or_else(std::env::temp_dir)
        .join(format!("claude-statusline-git-{sid}.cache"));
    if let Ok(body) = std::fs::read_to_string(&cache) {
        if file_age_secs(&cache).map(|a| a <= STATUS_TTL).unwrap_or(false) {
            let mut it = body.trim().split('\t');
            if let (Some(b), Some(s), Some(m), Some(u)) =
                (it.next(), it.next(), it.next(), it.next())
            {
                return Some((
                    b.to_string(),
                    s.parse().unwrap_or(0),
                    m.parse().unwrap_or(0),
                    u.parse().unwrap_or(0),
                ));
            }
        }
    }
    let fresh = status_fresh(cwd)?;
    let _ = std::fs::write(&cache, format!("{}\t{}\t{}\t{}", fresh.0, fresh.1, fresh.2, fresh.3));
    Some(fresh)
}

fn status_fresh(cwd: &str) -> Option<(String, i64, i64, i64)> {
    let out = Command::new("git")
        .args(["-C", cwd, "--no-optional-locks", "status", "--porcelain=v1", "--branch"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut branch = String::new();
    let (mut staged, mut modified, mut untracked) = (0i64, 0i64, 0i64);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            branch = parse_branch_header(rest);
        } else if line.starts_with("??") {
            untracked += 1;
        } else if line.len() >= 2 {
            let b = line.as_bytes();
            if b"MADRC".contains(&b[0]) {
                staged += 1;
            }
            if b"MADRC".contains(&b[1]) {
                modified += 1;
            }
        }
    }
    if branch.is_empty() {
        return None;
    }
    Some((branch, staged, modified, untracked))
}

// "main...origin/main [ahead 1]" → main;"No commits yet on main" → main;
// "HEAD (no branch)" → HEAD
pub fn parse_branch_header(h: &str) -> String {
    if let Some(r) = h.strip_prefix("No commits yet on ") {
        return r.split_whitespace().next().unwrap_or("").to_string();
    }
    if h.starts_with("HEAD") {
        return "HEAD".to_string();
    }
    h.split("...").next().unwrap_or(h).split_whitespace().next().unwrap_or("").to_string()
}

fn tag_cached(sid: &str, cwd: &str) -> Option<String> {
    let cache = project_root(cwd)
        .map(|r| r.join(".claude/state"))
        .unwrap_or_else(std::env::temp_dir)
        .join(format!("claude-statusline-tag-{}-{}.cache", sid, fnv8(cwd)));
    if let Ok(body) = std::fs::read_to_string(&cache) {
        if file_age_secs(&cache).map(|a| a <= TAG_TTL).unwrap_or(false) {
            let t = body.trim();
            return if t == "-" { None } else { Some(t.to_string()) };
        }
    }
    let fresh = tag_fresh(cwd);
    let _ = std::fs::write(&cache, fresh.clone().unwrap_or_else(|| "-".to_string()));
    fresh
}

fn tag_fresh(cwd: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["-C", cwd, "describe", "--tags"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_describe(String::from_utf8_lossy(&out.stdout).trim())
}

// `git describe --tags` 输出 "<tag>-<N>-g<sha>"(落后 N 提交)或精确 "<tag>"。
// 从右拆:-g<hex> 后缀 → 再拆 -<N>;N 非数字则视为 tag 名含连字符,退整体。
pub fn parse_describe_pub(s: &str) -> Option<String> {
    parse_describe(s)
}

fn parse_describe(s: &str) -> Option<String> {
    if s.is_empty() {
        return None;
    }
    if let Some((rest, gh)) = s.rsplit_once('-') {
        if gh.len() > 1
            && gh.starts_with('g')
            && gh[1..].chars().all(|c| c.is_ascii_hexdigit())
        {
            if let Some((tag, n)) = rest.rsplit_once('-') {
                if let Ok(count) = n.parse::<u32>() {
                    return Some(format!("{tag}+{count}"));
                }
            }
        }
    }
    Some(s.to_string())
}
