// MCP/LSP 面:沿用原 services.sh + scan-plugins.cjs 全语义(60s 缓存优先,
// 过期/空/缺失自足重算),但单进程零子进程完成。
// 语义不变:settings mcpServers + 项目 .mcp.json(向上三级)+ 会话发现缓存
// + 插件 manifest 扫描(enabled 名单过滤 + mcpServers/lspServers 键 + 插件根
// .mcp.json 补充 + cache 树按版本语义取最新 = ls -1v)+ marketplaces 树兜底。
// 缓存文件名与格式不变:与旧 bash 版互操作(升版窗口期共存)。
use crate::util::{file_age_secs, home, join_dots, read_json, tmp};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub struct Services {
    pub mcp: BTreeSet<String>,
    pub lsp: BTreeSet<String>,
}

const TTL_SECS: u64 = 60;

pub fn collect(session_id: &str, cwd: &str) -> Services {
    let cache = tmp().join(format!("claude-statusline-services-{session_id}.cache"));
    if let Ok(body) = std::fs::read_to_string(&cache) {
        let fresh = file_age_secs(&cache).map(|a| a <= TTL_SECS).unwrap_or(false);
        let non_empty = body.trim() != "MCP:\nLSP:";
        if fresh && non_empty {
            return parse(&body);
        }
    }
    let out = scan(session_id, cwd);
    let _ = std::fs::write(
        &cache,
        format!("MCP:{}\nLSP:{}", join_dots(&out.mcp), join_dots(&out.lsp)),
    );
    out
}

fn parse(body: &str) -> Services {
    let mut mcp = BTreeSet::new();
    let mut lsp = BTreeSet::new();
    for line in body.lines() {
        let pick = |x: &str, set: &mut BTreeSet<String>| {
            x.split(" · ").filter(|s| !s.is_empty()).for_each(|s| {
                set.insert(s.trim().to_string());
            });
        };
        if let Some(x) = line.strip_prefix("MCP:") {
            pick(x, &mut mcp);
        }
        if let Some(x) = line.strip_prefix("LSP:") {
            pick(x, &mut lsp);
        }
    }
    Services { mcp, lsp }
}

// ── 新鲜重算 ──

fn scan(session_id: &str, cwd: &str) -> Services {
    let mut mcp = BTreeSet::new();
    let mut lsp = BTreeSet::new();

    // 1. 用户 settings mcpServers
    if let Some(st) = read_json(&home().join(".claude/settings.json")) {
        obj_keys(st.get("mcpServers"), &mut mcp);
    }
    // 2. 项目 .mcp.json(向上爬三级)
    if let Some(keys) = project_mcp(cwd) {
        mcp.extend(keys);
    }
    // 3. 会话发现缓存(mcp__<server>__ 工具使用回写,旧 hook 遗产兼容)
    let mcp_cache = tmp().join(format!("claude-statusline-mcp-{session_id}.cache"));
    if let Ok(body) = std::fs::read_to_string(&mcp_cache) {
        for line in body.lines() {
            let l = line.trim();
            if !l.is_empty() {
                mcp.insert(l.to_string());
            }
        }
    }
    // 4. 插件 manifest
    for_each_enabled(&mut |_name, root, j| {
        obj_keys(j.get("mcpServers"), &mut mcp);
        obj_keys(j.get("lspServers"), &mut lsp);
        if let Some(m) = read_json(&root.join(".mcp.json")) {
            obj_keys(m.get("mcpServers"), &mut mcp);
        }
    });

    Services { mcp, lsp }
}

// 状态栏 LSP 显示名:服务器名 → 语言名(键名保持原命令名,只换显示面)。
// 未在表内的键原样显示。
const LSP_DISPLAY: &[(&str, &str)] = &[
    ("PSES", "pwsh"),
    ("gopls", "golang"),
    ("rumdl", "markdown"),
    ("rust-analyzer", "rust"),
    ("ty", "python"),
    ("typescript-language-server", "typescript"),
];

fn obj_keys(v: Option<&Value>, set: &mut BTreeSet<String>) {
    if let Some(o) = v.and_then(|x| x.as_object()) {
        for k in o.keys() {
            let disp = LSP_DISPLAY
                .iter()
                .find(|(s, _)| *s == k)
                .map(|(_, d)| d.to_string())
                .unwrap_or_else(|| k.clone());
            set.insert(disp);
        }
    }
}

// ── 插件扫描(原 scan-plugins.cjs 语义)──

fn enabled_plugins() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(st) = read_json(&home().join(".claude/settings.json")) else {
        return out;
    };
    if let Some(ep) = st.get("enabledPlugins").and_then(|v| v.as_object()) {
        for (k, v) in ep {
            if v.as_bool() == Some(true) {
                let name = k.split('@').next().unwrap_or("").to_string();
                if !name.is_empty() {
                    out.insert(name);
                }
            }
        }
    }
    out
}

// 遍历已启用插件的 (name, 插件根, plugin.json)
pub fn for_each_enabled(f: &mut dyn FnMut(&str, &Path, &Value)) {
    let enabled = enabled_plugins();
    for pf in manifest_paths() {
        let Some(j) = read_json(&pf) else { continue };
        let Some(name) = j.get("name").and_then(|n| n.as_str()) else { continue };
        if name.is_empty() || !enabled.contains(name) {
            continue;
        }
        // pf = <插件根>/.claude-plugin/plugin.json
        let Some(proot) = pf.parent().and_then(|p| p.parent()) else { continue };
        f(name, proot, &j);
    }
}

fn manifest_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let base = home().join(".claude/plugins");
    // marketplaces/ sparse 树:递归全扫(判例保留)
    walk(&base.join("marketplaces"), &mut |pf| out.push(pf));
    // cache/<marketplace>/<plugin>/<版本>/:只取语义最新版本(= ls -1v)
    if let Ok(mks) = std::fs::read_dir(base.join("cache")) {
        for mk in mks.flatten() {
            let mkd = mk.path();
            if !mkd.is_dir() {
                continue;
            }
            if let Ok(pls) = std::fs::read_dir(&mkd) {
                for pl in pls.flatten() {
                    let pld = pl.path();
                    if !pld.is_dir() {
                        continue;
                    }
                    if let Some(latest) = latest_version(&pld) {
                        out.push(pld.join(latest).join(".claude-plugin").join("plugin.json"));
                    }
                }
            }
        }
    }
    out
}

fn walk(dir: &Path, f: &mut impl FnMut(PathBuf)) {
    let es = match std::fs::read_dir(dir) {
        Ok(x) => x,
        Err(_) => return,
    };
    for e in es.flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        let fp = e.path();
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            walk(&fp, f);
        } else if name == "plugin.json" {
            f(fp);
        }
    }
}

fn latest_version(plug_dir: &Path) -> Option<String> {
    let mut vers: Vec<String> = std::fs::read_dir(plug_dir)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .collect();
    vers.sort_by_key(|v| version_key(v));
    vers.pop()
}

// "0.2.3" / "1.0.0-rc1" -> 数值分段序列,字典序比较即语义序
pub fn version_key(v: &str) -> Vec<u64> {
    v.split('.')
        .map(|p| {
            p.split(['-', '+'])
                .next()
                .unwrap_or(p)
                .parse::<u64>()
                .unwrap_or(0)
        })
        .collect()
}

// 项目 .mcp.json:向上爬三级,Windows 形(D:/)与 MSYS 形(/d/)都认
fn project_mcp(cwd: &str) -> Option<Vec<String>> {
    if cwd.is_empty() {
        return None;
    }
    let win = cwd.replace('\\', "/");
    let msys = msys_path(&win);
    let mut cands: Vec<PathBuf> = vec![];
    let mut cur: Vec<PathBuf> = vec![PathBuf::from(&win)];
    if let Some(m) = &msys {
        cur.push(PathBuf::from(m));
    }
    for _ in 0..3 {
        let mut next = vec![];
        for c in cur {
            cands.push(c.clone());
            if let Some(p) = c.parent() {
                next.push(p.to_path_buf());
            }
        }
        if next.is_empty() {
            break;
        }
        cur = next;
    }
    for c in cands {
        if let Some(j) = read_json(&c.join(".mcp.json")) {
            let mut keys = BTreeSet::new();
            obj_keys(j.get("mcpServers"), &mut keys);
            if !keys.is_empty() {
                return Some(keys.into_iter().collect());
            }
        }
    }
    None
}

// "D:/repos/x" -> "/d/repos/x";仅盘符形路径转换,其余 None
fn msys_path(p: &str) -> Option<String> {
    let b = p.as_bytes();
    if b.len() >= 3
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && (b[2] == b'/' || b[2] == b'\\')
    {
        let drive = (b[0] as char).to_ascii_lowercase();
        Some(format!("/{drive}{}", &p[2..]))
    } else {
        None
    }
}
