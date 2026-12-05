use serde_json::Value;
use std::path::{Path, PathBuf};

// lint:标准四查 + relations(声明式跨文件一致性)+ alint 外部门。
//   1. skills 面:每个 .claude/skills/*/ 有 SKILL.md 且带 name/description 头
//   2. sessions 索引:INDEX.md 行指向存在的 jsonl;孤儿 jsonl 点名
//   3. memory 指针:MEMORY.md 的 md 链接可解析
//   4. evo 配置:边表 src/dst 路径存在(缺只警不算红)
pub(super) fn lint_entry() -> i32 {
    lint()
}

fn lint() -> i32 {
    let mut findings: Vec<String> = Vec::new();

    // 1. skills
    if let Ok(es) = std::fs::read_dir(".claude/skills") {
        for e in es.flatten() {
            if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            let skill = e.path().join("SKILL.md");
            match std::fs::read_to_string(&skill) {
                Err(_) => findings.push(format!("skills: {name}/ 缺 SKILL.md")),
                Ok(body) => {
                    if !body.contains("name:") {
                        findings.push(format!("skills: {name}/SKILL.md 头缺 name:"));
                    }
                    if !body.contains("description:") {
                        findings.push(format!("skills: {name}/SKILL.md 头缺 description:"));
                    }
                }
            }
        }
    }

    // 2. sessions INDEX ↔ jsonl 对账
    // INDEX.md 进 git、jsonl 实体不进(gitignore 判例)——CI 上实体必然缺位,
    // 此时"INDEX 行无 jsonl"降为提示不计红;只有本机实体齐全时才把门。
    let sess_dir = Path::new(".claude/sessions");
    if sess_dir.is_dir() {
        let mut indexed: Vec<String> = Vec::new();
        let mut has_any_jsonl = false;
        if let Ok(idx) = std::fs::read_to_string(sess_dir.join("INDEX.md")) {
            for row in idx.lines().filter(|l| l.starts_with('|')) {
                // 两列形(日期|session)取第 2 列;四列形(短id|日期|原因|文件)取第 1 列。
                // 统一法:扫该行所有 UUID/短 id 形 token(8+ hex 字符段,非纯日期)
                // token 归一:剥反引号;形校验 = hex/连字符 only、≥8 hex、
                // 8-4-4-4-12 UUID 或 8 位短 id(排除纯数字日期)
                let id = row
                    .split('|')
                    .map(|s| s.trim().trim_matches('`'))
                    .find(|s| {
                        let h = s.chars().filter(|c| c.is_ascii_hexdigit()).count();
                        let ok_chars = s.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
                        let parts = s.split('-').count();
                        ok_chars && h >= 8 && (parts == 5 || (parts == 1 && s.len() == 8))
                    })
                    .unwrap_or("")
                    .to_string();
                if id.chars().next().map(|c| c.is_ascii_hexdigit()).unwrap_or(false) && id.len() >= 8 {
                    let f = sess_dir.join(format!("{id}.jsonl"));
                    // 短 id 形态:实体文件名是全 id,按前缀找
                    let exists = f.is_file()
                        || std::fs::read_dir(sess_dir)
                            .map(|es| {
                                es.flatten().any(|e| {
                                    let n = e.file_name().to_string_lossy().to_string();
                                    n.starts_with(id.as_str()) && n.ends_with(".jsonl")
                                })
                            })
                            .unwrap_or(false);
                    if exists {
                        has_any_jsonl = true;
                    } else if has_any_jsonl {
                        findings.push(format!("sessions: INDEX 行 {id} 无对应 jsonl(本机有实体时才把门)"));
                    } else {
                        eprintln!("  note: INDEX 行 {id} 的 jsonl 不在本仓(gitignore 实体,正常)");
                    }
                    indexed.push(id);
                }
            }
        }
        if let Ok(es) = std::fs::read_dir(sess_dir) {
            for e in es.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if let Some(id) = n.strip_suffix(".jsonl") {
                    // INDEX 可能记短 id(前 8 位)或全 id:前缀或全等均算已索引
                    let covered = indexed.iter().any(|i| i == id || id.starts_with(i.as_str()) && i.len() >= 8);
                    if !covered {
                        findings.push(format!("sessions: 孤儿归档 {id}.jsonl(补漏归档后未入 INDEX)"));
                    }
                }
            }
        }
    }

    // 3. memory 指针:](target) 截到首个 ')' 为止,容忍行尾说明文字;http(s) 外链不查
    // target 剥 CR(CRLF 行尾判例:herdr-ccoe 对拍实抓,CR 并进路径致假阳性)
    if let Ok(mem) = std::fs::read_to_string(".claude/memory/MEMORY.md") {
        for line in mem.lines() {
            if let Some(open) = line.find("](") {
                if let Some(target) = line[open + 2..].split(')').next().map(|t| t.trim()) {
                    if !target.is_empty()
                        && !target.starts_with("http://")
                        && !target.starts_with("https://")
                        && !Path::new(".claude/memory").join(target).is_file()
                    {
                        findings.push(format!("memory: MEMORY.md 指针 {target} 不存在"));
                    }
                }
            }
        }
    }

    // 4. evo 边表路径存在(警不算红)
    for (src, dst, _) in super::graph::load_edges(Path::new(".claude/evo.json")) {
        if !Path::new(&src).exists() {
            eprintln!("  warn: 边表 src 不存在: {src}");
        }
        if !Path::new(&dst).exists() {
            eprintln!("  warn: 边表 dst 不存在: {dst}");
        }
    }

    // 5. relations(内容级关系,alint 范式吸收):.claude/evo.json lint.relations 声明
    let rel_findings = run_relations();

    // 6. alint 外部门(声明即跑;binary 缺位警不阻门)
    let alint_findings = run_alint_gate();

    let total = findings.len() + rel_findings.len() + alint_findings;
    if total == 0 {
        println!("evo lint: 6 面全绿(skills/sessions/memory/evo/relations/alint)");
        0
    } else {
        println!("evo lint: {total} 项发现");
        for f in &findings {
            println!("  - {f}");
        }
        for f in &rel_findings {
            println!("  - {f}");
        }
        1
    }
}

// ── relations 引擎:声明式跨文件一致性检查 ──
// 范式吸收自 asamarts/alint(MIT/Apache 双许可):plugin_parity(versioning/
// key_parity 形)/ version_documented(versioning 形)/ plugin_dir_complete
// (every_matching_has+pair 形)/ markdown_links(markdown_links_resolve 形)/
// agent_context(agent-context 规则集形)。规则声明在 .claude/evo.json
// `lint.relations`,项目自持、进 git。
fn run_relations() -> Vec<String> {
    let Some(cfg) = crate::util::read_json(Path::new(".claude/evo.json")) else {
        return vec![];
    };
    let Some(rels) = cfg.get("lint").and_then(|l| l.get("relations")).and_then(|r| r.as_array())
    else {
        return vec![];
    };
    let mut out = Vec::new();
    for rel in rels {
        let kind = rel.get("kind").and_then(|k| k.as_str()).unwrap_or("");
        match kind {
            "plugin_parity" => plugin_parity(rel, &mut out),
            "version_documented" => version_documented(rel, &mut out),
            "plugin_dir_complete" => plugin_dir_complete(rel, &mut out),
            "markdown_links" => markdown_links(rel, &mut out),
            "agent_context" => agent_context(rel, &mut out),
            "adr_structure" => adr_structure(rel, &mut out),
            "rules_paths" => rules_paths(rel, &mut out),
            "term_rules" => term_rules(rel, &mut out),
            "doc_gates_echo" => super::relations::doc_gates_echo(rel, &mut out),
            "struct_field_documented" => super::relations::struct_field_documented(rel, &mut out),
            "code_symbol_documented" => super::relations::code_symbol_documented(rel, &mut out),
            "dir_index_parity" => super::relations::dir_index_parity(rel, &mut out),
            "hook_shape" => super::relations::hook_shape(rel, &mut out),
            "hook_dispatch_parity" => super::relations::hook_dispatch_parity(rel, &mut out),
            "project_skills_shape" => super::relations::project_skills_shape(rel, &mut out),
            "secret_untracked" => super::relations::secret_untracked(rel, &mut out),
            "adr_governance" => super::relations::adr_governance(rel, &mut out),
            "md_governance" => super::relations::md_governance(rel, &mut out),
            "code_anchor" => super::relations::code_anchor(rel, &mut out),
            "plugin_mcp_parity" => super::relations::plugin_mcp_parity(rel, &mut out),
            other => out.push(format!("relations: 未知 kind {other}(检查 evo.json 拼写)")),
        }
    }
    out
}

// marketplace 条目 ↔ plugin.json:版本与描述逐字一致(版本 bump 只改一边即红)
fn plugin_parity(rel: &Value, out: &mut Vec<String>) {
    let mp_path = rel.get("marketplace").and_then(|m| m.as_str()).unwrap_or(".claude-plugin/marketplace.json");
    let Some(mp) = crate::util::read_json(Path::new(mp_path)) else {
        out.push(format!("relations/plugin_parity: 读不了 {mp_path}"));
        return;
    };
    let Some(listed) = mp.get("plugins").and_then(|p| p.as_array()) else {
        out.push(format!("relations/plugin_parity: {mp_path} 无 plugins 数组"));
        return;
    };
    for p in listed {
        let name = p.get("name").and_then(|n| n.as_str()).unwrap_or("");
        let mf = Path::new("plugins").join(name).join(".claude-plugin/plugin.json");
        let Some(m) = crate::util::read_json(&mf) else {
            out.push(format!("relations/plugin_parity: {name} 无 plugin.json({})", mf.display()));
            continue;
        };
        let mv = p.get("version").and_then(|v| v.as_str()).unwrap_or("");
        let pv = m.get("version").and_then(|v| v.as_str()).unwrap_or("");
        if mv != pv {
            out.push(format!("relations/plugin_parity: {name} marketplace={mv} != plugin.json={pv}"));
        }
        let md = p.get("description").and_then(|d| d.as_str()).unwrap_or("");
        let pd = m.get("description").and_then(|d| d.as_str()).unwrap_or("");
        if md != pd {
            out.push(format!("relations/plugin_parity: {name} marketplace 与 plugin.json description 不一致"));
        }
    }
}

// 每插件版本必须被 CHANGELOG 与根 README 提及(升版漏记即红)
fn version_documented(rel: &Value, out: &mut Vec<String>) {
    let docs: Vec<&str> = rel
        .get("docs")
        .and_then(|d| d.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).collect())
        .unwrap_or_else(|| vec!["CHANGELOG.md", "README.md"]);
    let bodies: Vec<(String, String)> = docs
        .iter()
        .filter_map(|d| std::fs::read_to_string(d).ok().map(|b| (d.to_string(), b)))
        .collect();
    // 扫 plugins/*/.claude-plugin/plugin.json
    if let Ok(es) = walk_plugins() {
        for (name, mf) in es {
            let Some(m) = crate::util::read_json(&mf) else { continue };
            let ver = m.get("version").and_then(|v| v.as_str()).unwrap_or("");
            for (d, body) in &bodies {
                let needle = format!("**{ver}**");
                if !body.contains(&needle) && !body.contains(&format!("| {ver} |")) {
                    out.push(format!("relations/version_documented: {name} v{ver} 未见于 {d}(补记或 bump 未同步)"));
                }
            }
        }
    }
}

// 每插件目录三件齐:plugin.json(name==目录名)/ README.md / skills frontmatter name==目录名
fn plugin_dir_complete(_rel: &Value, out: &mut Vec<String>) {
    if let Ok(es) = walk_plugins() {
        for (name, mf) in es {
            let root = mf.parent().and_then(|p| p.parent()).map(|p| p.to_path_buf()).unwrap_or_default();
            let Some(m) = crate::util::read_json(&mf) else {
                out.push(format!("relations/plugin_dir_complete: {name} plugin.json 不可读"));
                continue;
            };
            let pname = m.get("name").and_then(|n| n.as_str()).unwrap_or("");
            if pname != name {
                out.push(format!("relations/plugin_dir_complete: {name} plugin.json name={pname} != 目录名"));
            }
            if !root.join("README.md").is_file() {
                out.push(format!("relations/plugin_dir_complete: {name} 缺 README.md"));
            }
            // skills frontmatter name 对齐目录名
            if let Ok(sks) = std::fs::read_dir(root.join("skills")) {
                for sk in sks.flatten() {
                    if !sk.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                        continue;
                    }
                    let skn = sk.file_name().to_string_lossy().to_string();
                    let smd = sk.path().join("SKILL.md");
                    let Some(body) = std::fs::read_to_string(&smd).ok() else {
                        out.push(format!("relations/plugin_dir_complete: {name}/skills/{skn} 缺 SKILL.md"));
                        continue;
                    };
                    // frontmatter name: 行
                    let fm_name = body
                        .lines()
                        .find(|l| l.starts_with("name:"))
                        .and_then(|l| l["name:".len()..].trim().to_string().split_whitespace().next().map(String::from))
                        .unwrap_or_default();
                    if fm_name != skn {
                        out.push(format!(
                            "relations/plugin_dir_complete: {name}/skills/{skn} frontmatter name={fm_name} != 目录名"
                        ));
                    }
                    // 触发语(>- 折叠形兼容)
                    let fm_end = body[3..].find("
---").map(|i| i + 3).unwrap_or(body.len().min(800));
                    let desc_block: String = body[..fm_end.min(body.len())]
                        .lines()
                        .skip_while(|l| !l.starts_with("description:"))
                        .take(8)
                        .collect::<Vec<_>>()
                        .join(" ");
                    if !desc_block.contains("Use when") && !desc_block.contains("当用户") && !desc_block.contains("时使用") && !desc_block.contains("Use this skill") && !desc_block.contains("or when") && !desc_block.contains("should be used when") && !desc_block.contains("whenever") {
                        out.push(format!(
                            "relations/plugin_dir_complete: {name}/skills/{skn} description 无触发场景"
                        ));
                    }
                    let lines = body.lines().count();
                    if lines > 500 {
                        out.push(format!("relations/plugin_dir_complete: {name}/skills/{skn} {lines} 行超 500 帽"));
                    }
                    if let Ok(refs) = std::fs::read_dir(sk.path().join("references")) {
                        for rf in refs.flatten() {
                            let rn = rf.file_name().to_string_lossy().to_string();
                            if !body.contains(&rn) {
                                out.push(format!("relations/plugin_dir_complete: {name}/skills/{skn}/references/{rn} 未被 SKILL.md 引用"));
                            }
                        }
                    }
                }
            }
        }
    }
}

// 全仓 md 相对链接可解析(跳过 http/锚点/反引号行)
fn markdown_links(rel: &Value, out: &mut Vec<String>) {
    let includes: Vec<String> = rel
        .get("include")
        .and_then(|i| i.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_else(|| vec!["**/*.md".into()]);
    let mut files = Vec::new();
    for pat in includes {
        collect_globs(&pat, &mut files);
    }
    for f in files {
        let Ok(body) = std::fs::read_to_string(&f) else { continue };
        let base = Path::new(&f).parent().unwrap_or(Path::new(".")).to_path_buf();
        let mut in_code = false;
        for line in body.lines() {
            let t = line.trim();
            if t.starts_with("```") {
                in_code = !in_code;
                continue;
            }
            if in_code {
                continue;
            }
            let mut rest = line;
            while let Some(open) = rest.find("](") {
                let after = &rest[open + 2..];
                let Some(target) = after.split(')').next().map(|t| t.trim()) else { break };
                let t = target;
                let t = t.split('#').next().unwrap_or("").trim().to_string();
                if t.is_empty() {
                    rest = after;
                    continue;
                }
                if t.contains(' ') || t.contains('"') || t.starts_with('<') {
                    rest = after;
                    continue; // 带空格/尖括号的非路径文本(自然语言链接),跳过
                }
                if !t.starts_with("http://") && !t.starts_with("https://") && !t.starts_with("alint://") {
                    let p = if t.starts_with('/') { PathBuf::from(t.trim_start_matches('/')) } else { base.join(&t) };
                    if !p.exists() {
                        out.push(format!("relations/markdown_links: {} 链接 {t} 不可解析", f.replace('\\', "/")));
                    }
                }
                rest = &after[t.len().min(after.len())..];
            }
        }
    }
}

// Claude Code 开发体系健康:CLAUDE.md 存在且非桩非膨胀(alint agent-context 形)
fn agent_context(rel: &Value, out: &mut Vec<String>) {
    let files: Vec<&str> = rel
        .get("context_files")
        .and_then(|c| c.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).collect())
        .unwrap_or(vec!["CLAUDE.md"]);
    let mut found = false;
    for f in files {
        if let Ok(body) = std::fs::read_to_string(f) {
            found = true;
            let lines = body.lines().count();
            if lines < 10 {
                out.push(format!("relations/agent_context: {f} 仅 {lines} 行(桩文件,填实或删除)"));
            }
            if lines > 300 {
                out.push(format!("relations/agent_context: {f} {lines} 行超 300(膨胀,拆分并链接)"));
            }
        }
    }
    if !found {
        out.push("relations/agent_context: 无 CLAUDE.md(Claude Code 开发体系上下文文件缺失)".into());
    }
}

// ADR 文档结构:编号递增不回收 / 状态行合法 / 必备节(背景/决策/后果) /
// 索引对账(README 列每个 ADR;superseded 指向继任者)。
// 先例:herdr-ccoe docs/decisions/(cosmos PROCESS 铁律:rejected 也入册、
// 已合入永不删、修订走新 ADR);alint markdown_required_headings 形。
fn adr_structure(rel: &Value, out: &mut Vec<String>) {
    let root = rel.get("dir").and_then(|d| d.as_str()).unwrap_or("docs/decisions");
    let dir = Path::new(root);
    if !dir.is_dir() {
        return; // 无 ADR 目录 = 未启用,不算发现
    }
    let mut adrs: Vec<(String, String)> = Vec::new(); // (编号, 文件名)
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if !n.starts_with("ADR-") || !n.ends_with(".md") {
            continue;
        }
        let num = n[4..].split('-').next().unwrap_or("").to_string();
        adrs.push((num, n));
    }
    adrs.sort();
    // 编号唯一不回收
    let mut seen = std::collections::HashSet::new();
    for (num, n) in &adrs {
        if !seen.insert(num.clone()) {
            out.push(format!("relations/adr_structure: {root}/{n} 编号 {num} 重复"));
        }
    }
    let valid_status: Vec<String> = rel
        .get("statuses")
        .and_then(|s| s.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_else(|| vec!["proposed".into(), "accepted".into(), "rejected".into(), "superseded".into(), "提案中".into(), "实施中".into(), "已完成".into(), "已废弃".into()]);
    let rel_secs: Vec<String> = rel
        .get("sections")
        .and_then(|s| s.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_else(|| vec!["## 背景".into(), "## 决策".into(), "## 后果".into()]);
    for (_, n) in &adrs {
        let p = dir.join(n);
        let Ok(body) = std::fs::read_to_string(&p) else {
            out.push(format!("relations/adr_structure: {root}/{n} 不可读"));
            continue;
        };
        for sec in &rel_secs {
            if !body.contains(sec.as_str()) {
                out.push(format!("relations/adr_structure: {root}/{n} 缺必备节 {sec}"));
            }
        }
        let status_line = body.lines().find(|l| l.starts_with("状态") || l.trim_start().starts_with("- 状态"));
        match status_line {
            None => out.push(format!("relations/adr_structure: {root}/{n} 缺状态行")),
            Some(l) => {
                let ok = valid_status.iter().any(|s| l.contains(s))
                    || l.contains("superseded by");
                if !ok {
                    out.push(format!("relations/adr_structure: {root}/{n} 状态行非法:{l}"));
                }
            }
        }
    }
    // 索引对账:README.md 列出每个 ADR 文件名
    let idx = dir.join("README.md");
    if let Ok(idx_body) = std::fs::read_to_string(&idx) {
        for (_, n) in &adrs {
            if !idx_body.contains(n.as_str()) {
                out.push(format!("relations/adr_structure: {root}/README.md 索引缺 {n}"));
            }
        }
    }
}

// rules frontmatter paths 域:.claude/rules/*.md 必带 paths(路径域载入契约,
// 省 Claude 上下文;先例:D:/repos 七仓 rules 全带)。
fn rules_paths(_rel: &Value, out: &mut Vec<String>) {
    let dir = Path::new(".claude/rules");
    let Ok(es) = std::fs::read_dir(dir) else { return };
    for e in es.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if !n.ends_with(".md") {
            continue;
        }
        let Ok(body) = std::fs::read_to_string(e.path()) else { continue };
        if !body.starts_with("---") {
            out.push(format!("relations/rules_paths: .claude/rules/{n} 缺 frontmatter"));
            continue;
        }
        // frontmatter 块内查 paths:
        let fm_end = body[3..].find("\n---").map(|i| i + 3).unwrap_or(body.len());
        let fm = &body[..fm_end];
        if !fm.lines().any(|l| l.trim_start().starts_with("paths:")) {
            out.push(format!("relations/rules_paths: .claude/rules/{n} frontmatter 缺 paths 域"));
        }
    }
}

// 受控术语表(vulnforge docs-style 形):禁用近义词扫描,例外上下文放行。
// 规则声明:{"kind":"term_rules","include":[...],"rules":[{"pattern":"机器","term":"状态机","exception":"跨机器|新机器"}]}
// Rust 无 regex 依赖:pattern/exception 按字面量子串匹配(够当前用例;
// 需要真 regex 时升 regex crate)。
fn term_rules(rel: &Value, out: &mut Vec<String>) {
    let Some(rules) = rel.get("rules").and_then(|r| r.as_array()) else { return };
    if rules.is_empty() {
        return;
    }
    let includes: Vec<String> = rel
        .get("include")
        .and_then(|i| i.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_else(|| vec!["**/*.md".into()]);
    let mut files = Vec::new();
    for pat in &includes {
        collect_globs(pat, &mut files);
    }
    for f in files {
        let Ok(body) = std::fs::read_to_string(&f) else { continue };
        for r in rules {
            let pat = r.get("pattern").and_then(|p| p.as_str()).unwrap_or("");
            let term = r.get("term").and_then(|t| t.as_str()).unwrap_or("");
            let exc = r.get("exception").and_then(|e| e.as_str()).unwrap_or("");
            if pat.is_empty() {
                continue;
            }
            let mut rest: &str = &body;
            let mut consumed = 0usize;
            let mut hits = 0usize;
            while let Some(rel_i) = rest.find(pat) {
                let i = consumed + rel_i;
                // 例外上下文:命中点前后 24 字节内含 exception 任一 '|' 分支;
                // exception 为空 = 无例外,必违例
                let ctx_start = floor_char_boundary(&body, i.saturating_sub(24));
                let ctx_end = ceil_char_boundary(&body, (i + pat.len() + 24).min(body.len()));
                let ctx = &body[ctx_start..ctx_end];
                let exc_hit = !exc.is_empty() && exc.split('|').any(|e| !e.is_empty() && ctx.contains(e.trim()));
                if !exc_hit {
                    hits += 1;
                    if hits <= 3 {
                        let line = body[..i].matches('\n').count() + 1;
                        out.push(format!(
                            "relations/term_rules: {f}:{line} 违例「{pat}」(正术语:{term})"
                        ));
                    }
                }
                let adv = ceil_char_boundary(&body, i + pat.len());
                consumed = adv;
                rest = &body[adv..];
            }
            if hits > 3 {
                out.push(format!("relations/term_rules: {f} 「{pat}」另有 {} 处违例", hits - 3));
            }
        }
    }
}

// 字节索引回退/前进到 char 边界(UTF-8 中文语料安全;1.108 稳定前自持)
fn floor_char_boundary(s: &str, mut i: usize) -> usize {
    if i >= s.len() {
        return s.len();
    }
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn ceil_char_boundary(s: &str, mut i: usize) -> usize {
    if i >= s.len() {
        return s.len();
    }
    while i < s.len() && !s.is_char_boundary(i) {
        i += 1;
    }
    i
}

// plugins/*/.claude-plugin/plugin.json → (插件名, manifest 路径)
fn walk_plugins() -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    for e in std::fs::read_dir("plugins")? {
        let e = e?;
        if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        let mf = e.path().join(".claude-plugin/plugin.json");
        if mf.is_file() {
            out.push((name, mf));
        }
    }
    Ok(out)
}

// 极简 glob:**/*.md、dir/**/*.md 与字面文件路径(本项目用例足够,不引 glob 依赖)
fn collect_globs(pat: &str, out: &mut Vec<String>) {
    let walk = |root: &Path, out: &mut Vec<String>| {
        fn rec(dir: &Path, out: &mut Vec<String>) {
            if let Ok(es) = std::fs::read_dir(dir) {
                for e in es.flatten() {
                    let n = e.file_name().to_string_lossy().to_string();
                    if n.starts_with('.') || n == "node_modules" || n == "target" || n == ".git" {
                        continue;
                    }
                    let p = e.path();
                    if p.is_dir() {
                        rec(&p, out);
                    } else if n.ends_with(".md") {
                        out.push(p.to_string_lossy().replace('\\', "/"));
                    }
                }
            }
        }
        rec(root, out);
    };
    if let Some(dir) = pat.strip_suffix("/**/*.md") {
        if dir.is_empty() {
            walk(Path::new("."), out);
        } else {
            walk(Path::new(dir), out);
        }
    } else if Path::new(pat).is_file() {
        out.push(pat.to_string());
    }
}

// alint 外部门:binary 缺位警不阻门;warning+ 级发现计红,info 不计
fn run_alint_gate() -> usize {
    let Some(cfg) = crate::util::read_json(Path::new(".claude/evo.json")) else { return 0 };
    let Some(alint) = cfg.get("lint").and_then(|l| l.get("alint")) else { return 0 };
    let bin = alint.get("binary").and_then(|b| b.as_str()).unwrap_or("alint");
    let config = alint.get("config").and_then(|c| c.as_str()).unwrap_or(".alint.yml");
    if !Path::new(config).is_file() {
        return 0; // 无 alint 配置 = 未启用,不算发现
    }
    let out = std::process::Command::new(bin)
        .arg("check")
        .arg("--format")
        .arg("json")
        .output();
    let Ok(out) = out else {
        eprintln!("  warn: alint 未装(装:curl -fsSL https://alint.org/install.sh | bash);relations 面照常把门");
        return 0;
    };
    if !out.status.success() {
        // 解析 JSON 数失败级别
        let s = String::from_utf8_lossy(&out.stdout);
        let v: Value = match serde_json::from_str(&s) {
            Ok(v) => v,
            Err(_) => {
                eprintln!("  warn: alint 输出解析失败(exit {:?})", out.status.code());
                return 0;
            }
        };
        let mut red = 0;
        if let Some(viol) = v.get("violations").and_then(|x| x.as_array()) {
            for f in viol {
                let level = f.get("level").and_then(|l| l.as_str()).unwrap_or("");
                let id = f.get("rule_id").and_then(|r| r.as_str()).or_else(|| f.get("id").and_then(|r| r.as_str())).unwrap_or("?");
                let path = f.get("path").and_then(|p| p.as_str()).unwrap_or("");
                if level == "error" || level == "warning" {
                    println!("  - alint[{level}] {id} {path}");
                    red += 1;
                }
            }
        }
        return red;
    }
    0
}
