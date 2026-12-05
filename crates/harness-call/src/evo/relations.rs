use serde_json::Value;
use std::path::Path;

// ══ 通用吸收系(pve-mcp system-lint 十查吸收,声明式通用化)══
// 全部规则声明在 .claude/evo.json lint.relations,零硬编码项目路径。

// 门描述文档必须提及指定关键词(justfile ci 形):
// {"kind":"doc_gates_echo","docs":["README.md"],"must_mention":["just ci","clippy"]}
pub(super) fn doc_gates_echo(rel: &Value, out: &mut Vec<String>) {
    let docs: Vec<String> = rel
        .get("docs")
        .and_then(|d| d.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_default();
    let must: Vec<String> = rel
        .get("must_mention")
        .and_then(|m| m.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_default();
    if docs.is_empty() || must.is_empty() {
        return;
    }
    for d in docs {
        let Ok(body) = std::fs::read_to_string(&d) else {
            out.push(format!("relations/doc_gates_echo: {d} 不可读"));
            continue;
        };
        for m in &must {
            // 「a|b」= 词面 OR(任一形即满足;kebab/snake 双形常用)
            let hit = m.split('|').any(|alt| body.contains(alt));
            if !hit {
                out.push(format!("relations/doc_gates_echo: {d} 未提及门关键词「{m}」"));
            }
        }
    }
}

// struct 字段必须出现在示例文件(config.rs ↔ toml.example 形):
// {"kind":"struct_field_documented","source":"src/config.rs","target":"app.toml.example"}
pub(super) fn struct_field_documented(rel: &Value, out: &mut Vec<String>) {
    let src = rel.get("source").and_then(|s| s.as_str()).unwrap_or("");
    let tgt = rel.get("target").and_then(|t| t.as_str()).unwrap_or("");
    if src.is_empty() || tgt.is_empty() {
        return;
    }
    let Ok(source) = std::fs::read_to_string(src) else { return };
    let Ok(target) = std::fs::read_to_string(tgt) else { return };
    for line in source.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("pub ") else { continue };
        let Some(colon) = rest.find(':') else { continue };
        let field = rest[..colon].trim();
        if field.is_empty() || !field.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
            continue;
        }
        // 排除 pub fn/struct/enum 等声明行(非数据字段)
        let first_word = field.split_whitespace().next().unwrap_or(field);
        if matches!(first_word, "fn" | "struct" | "enum" | "trait" | "mod" | "use" | "const") {
            continue;
        }
        // field 含空格(fn 签名)跳过
        if field.contains(' ') {
            continue;
        }
        if !target.contains(field) {
            out.push(format!("relations/struct_field_documented: {src} 字段 {field} 未见于 {tgt}"));
        }
    }
}

// 代码符号(按行 marker 提取)必须出现在文档(mcp.rs #[tool] ↔ README 表形):
// {"kind":"code_symbol_documented","source":"src/mcp.rs","extract":{"marker":"async fn "},"doc":"README.md"}
pub(super) fn code_symbol_documented(rel: &Value, out: &mut Vec<String>) {
    let src = rel.get("source").and_then(|s| s.as_str()).unwrap_or("");
    let doc = rel.get("doc").and_then(|d| d.as_str()).unwrap_or("");
    let marker = rel.pointer("/extract/marker").and_then(|m| m.as_str()).unwrap_or("");
    if src.is_empty() || doc.is_empty() || marker.is_empty() {
        return;
    }
    let Ok(source) = std::fs::read_to_string(src) else { return };
    let Ok(doc_body) = std::fs::read_to_string(doc) else { return };
    let mut symbols: Vec<String> = Vec::new();
    let mut rest = source.as_str();
    while let Some(i) = rest.find(marker) {
        let after = &rest[i + marker.len()..];
        let id: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let id_len = id.len();
        if !id.is_empty() && !symbols.contains(&id) {
            symbols.push(id);
        }
        rest = &after[id_len.min(after.len())..];
    }
    if symbols.is_empty() {
        out.push(format!(
            "relations/code_symbol_documented: {src} 按 marker「{marker}」提不出符号(提取器失效?)"
        ));
        return;
    }
    for s in &symbols {
        if !doc_body.contains(s.as_str()) {
            out.push(format!("relations/code_symbol_documented: {src} 符号 {s} 未见于 {doc}"));
        }
    }
}

// 目录 ↔ 索引 README 双向对账(.research 形):
// {"kind":"dir_index_parity","dir":".research","index":".research/README.md"}
pub(super) fn dir_index_parity(rel: &Value, out: &mut Vec<String>) {
    let dir = rel.get("dir").and_then(|d| d.as_str()).unwrap_or("");
    let idx = rel.get("index").and_then(|i| i.as_str()).unwrap_or("");
    if dir.is_empty() || idx.is_empty() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut dirs: Vec<String> = Vec::new();
    for e in entries.flatten() {
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            dirs.push(e.file_name().to_string_lossy().to_string());
        }
    }
    let Ok(body) = std::fs::read_to_string(idx) else { return };
    for d in &dirs {
        let needle = format!("({d}/)");
        if !body.contains(&needle) {
            out.push(format!("relations/dir_index_parity: {dir}/{d} 目录存在但 {idx} 无行"));
        }
    }
}

// settings.json 引用的 hook 文件必须存在(hook-shape 形)
pub(super) fn hook_shape(_rel: &Value, out: &mut Vec<String>) {
    let Ok(body) = std::fs::read_to_string(".claude/settings.json") else { return };
    for token in [".mjs", ".sh"] {
        let mut rest = body.as_str();
        while let Some(i) = rest.find(token) {
            let seg = &rest[..i + token.len()];
            let start = seg.rfind(['"', '/', ' ']).map(|p| p + 1).unwrap_or(0);
            let name = &seg[start..];
            if name.contains('/') || name.contains('"') {
                let base = name.rsplit('/').next().unwrap_or(name);
                if base.len() > token.len() && !Path::new(".claude/hooks").join(base).is_file() {
                    out.push(format!("relations/hook_shape: settings 引用 {base} 但 .claude/hooks/ 无此文件"));
                }
            }
            rest = &rest[i + token.len()..];
        }
    }
}

// hook 注册面 × dispatch 实现面双向对账(死代码门):
// 注册未实现 = 运行时无效注册;实现未注册 = 死处理器(判例:bash-hint/tool-fix
// 改名 tool-hint 后 dispatch 死别名残留三轮)。声明:
// {"kind":"hook_dispatch_parity","plugins_root":"plugins","dispatch_src":"crates/.../hookctl.rs"}
pub(super) fn hook_dispatch_parity(rel: &Value, out: &mut Vec<String>) {
    let plugins_root = rel.get("plugins_root").and_then(|x| x.as_str()).unwrap_or("plugins");
    let dispatch_src = rel
        .get("dispatch_src")
        .and_then(|x| x.as_str())
        .unwrap_or("crates/harness-call/src/hookctl.rs");
    let mut registered: Vec<String> = Vec::new();
    let Ok(es) = std::fs::read_dir(plugins_root) else { return };
    for e in es.flatten() {
        let pj = e.path().join(".claude-plugin").join("plugin.json");
        let Ok(body) = std::fs::read_to_string(&pj) else { continue };
        let mut rest = body.as_str();
        while let Some(i) = rest.find("hook.sh ") {
            let tail = &rest[i + "hook.sh ".len()..];
            let name: String = tail
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !name.is_empty() && !registered.contains(&name) {
                registered.push(name);
            }
            rest = tail;
        }
    }
    let mut dispatched: Vec<String> = Vec::new();
    if let Ok(src) = std::fs::read_to_string(dispatch_src) {
        // dispatch match 体:从 "fn dispatch" 起到首个顶格 "}" 止
        if let Some(s) = src.find("fn dispatch") {
            let body = &src[s..];
            let end = body.find("\n}").unwrap_or(body.len());
            for l in body[..end].lines() {
                let t = l.trim_start();
                let Some(rest) = t.strip_prefix('"') else { continue };
                if let Some(name) = rest.split('"').next() {
                    if !name.is_empty()
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                        && !dispatched.contains(&name.to_string())
                    {
                        dispatched.push(name.to_string());
                    }
                }
            }
        }
    } else {
        out.push(format!("relations/hook_dispatch_parity: {dispatch_src} 不可读"));
        return;
    }
    for r in &registered {
        if !dispatched.contains(r) {
            out.push(format!("relations/hook_dispatch_parity: 注册面 hook.sh {r} 在 dispatch 无实现(无效注册)"));
        }
    }
    for d in &dispatched {
        if !registered.contains(d) {
            out.push(format!("relations/hook_dispatch_parity: dispatch 「{d}」 无任何 plugin.json 注册(死处理器)"));
        }
    }
}

// 项目 .claude/skills/*/SKILL.md frontmatter name/description(skill-shape 形)
pub(super) fn project_skills_shape(_rel: &Value, out: &mut Vec<String>) {
    let dir = Path::new(".claude/skills");
    let Ok(es) = std::fs::read_dir(dir) else { return };
    for e in es.flatten() {
        if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        let Ok(body) = std::fs::read_to_string(e.path().join("SKILL.md")) else {
            out.push(format!("relations/project_skills_shape: .claude/skills/{name}/ 缺 SKILL.md"));
            continue;
        };
        let has_name = body.lines().any(|l| l.starts_with("name:") && l.trim().len() > 5);
        if !has_name {
            out.push(format!("relations/project_skills_shape: {name}/SKILL.md frontmatter 缺 name"));
        }
        // description 可能是 >- 折叠形(触发语在后续缩进行):取 frontmatter 块整体判断
        let fm_end = body[3..].find("
---").map(|i| i + 3).unwrap_or(body.len().min(600));
        let fm = &body[..fm_end.min(body.len())];
        let desc_block: String = fm.lines().skip_while(|l| !l.starts_with("description:")).take(8).collect::<Vec<_>>().join(" ");
        if desc_block.is_empty() {
            out.push(format!("relations/project_skills_shape: {name}/SKILL.md frontmatter 缺 description"));
        } else if !desc_block.contains("Use when") && !desc_block.contains("当用户") && !desc_block.contains("时使用") && !desc_block.contains("Use this skill") && !desc_block.contains("or when") && !desc_block.contains("should be used when") {
            out.push(format!("relations/project_skills_shape: {name}/SKILL.md description 无触发场景(需 'Use when…/当用户…')"));
        }
        let lines = body.lines().count();
        if lines > 500 {
            out.push(format!("relations/project_skills_shape: {name}/SKILL.md {lines} 行超 500 帽,细节拆 references/"));
        }
        // references/ 孤儿文件:未被 SKILL.md 引用
        if let Ok(refs) = std::fs::read_dir(e.path().join("references")) {
            for rf in refs.flatten() {
                let rn = rf.file_name().to_string_lossy().to_string();
                if !body.contains(&rn) {
                    out.push(format!("relations/project_skills_shape: {name}/references/{rn} 未被 SKILL.md 引用(孤儿文件)"));
                }
            }
        }
    }
}

// 秘密文件必须被 gitignore(credential 红线形):
// {"kind":"secret_untracked","file":"pve-mcp.toml"}
pub(super) fn secret_untracked(rel: &Value, out: &mut Vec<String>) {
    let file = rel.get("file").and_then(|f| f.as_str()).unwrap_or("");
    if file.is_empty() {
        return;
    }
    let Ok(gi) = std::fs::read_to_string(".gitignore") else { return };
    let hit = gi
        .lines()
        .map(|l| l.trim().trim_end_matches('\r'))
        .any(|l| l == file);
    if !hit {
        out.push(format!("relations/secret_untracked: .gitignore 未含 {file}(秘密文件可被误提交)"));
    }
}

// README 插件清单行的 MCP 归属对账(MCP 迁移后文档漂移判例):
// {"kind":"plugin_mcp_parity","plugins_root":"plugins","doc":"README.md"}
// 事实源 = plugins/*/.mcp.json 的 mcpServers 键(谁拥有哪个 MCP)。
// ① 清单表行含其他插件拥有的 MCP 名 → 归属漂移(openobserve 迁 dev 后 context 行残留判例)
// ② 清单表行缺自有 MCP 名 → 登记不全
pub(super) fn plugin_mcp_parity(rel: &Value, out: &mut Vec<String>) {
    let root = rel.get("plugins_root").and_then(|p| p.as_str()).unwrap_or("plugins");
    let doc = rel.get("doc").and_then(|d| d.as_str()).unwrap_or("README.md");
    // 1. 收集各插件 MCP server 名(事实源)
    let mut owners: Vec<(String, Vec<String>)> = Vec::new();
    let Ok(es) = std::fs::read_dir(root) else { return };
    for e in es.flatten() {
        if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let pname = e.file_name().to_string_lossy().to_string();
        let Ok(body) = std::fs::read_to_string(e.path().join(".mcp.json")) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&body) else { continue };
        let mut names: Vec<String> = Vec::new();
        if let Some(servers) = v.get("mcpServers").and_then(|s| s.as_object()) {
            for k in servers.keys() {
                names.push(k.clone());
            }
        }
        if !names.is_empty() {
            owners.push((pname, names));
        }
    }
    if owners.is_empty() {
        return;
    }
    let Ok(doc_body) = std::fs::read_to_string(doc) else { return };
    // 2. 逐插件清单表行对账(行锚 = [name](plugins/name/README.md) 且表行形)
    for (pname, own) in &owners {
        let anchor = format!("[{pname}](plugins/{pname}/README.md)");
        let Some(row) = doc_body
            .lines()
            .find(|l| l.contains(&anchor) && l.trim_start().starts_with('|'))
        else {
            continue; // 行缺位由 version_documented/plugin_dir_complete 把门,不重复
        };
        for (other, oservers) in &owners {
            if other == pname {
                continue;
            }
            for s in oservers {
                if row.contains(s.as_str()) {
                    out.push(format!(
                        "relations/plugin_mcp_parity: {doc} {pname} 清单行提及 {other} 插件的 MCP「{s}」(归属漂移)"
                    ));
                }
            }
        }
        for s in own {
            if !row.contains(s.as_str()) {
                out.push(format!(
                    "relations/plugin_mcp_parity: {doc} {pname} 清单行未提及自有 MCP「{s}」"
                ));
            }
        }
    }
}

// 治理完整性 + ADR 关联(mcp2cli 第三役判例):
// {"kind":"adr_governance","retired":["tools/system-lint.mjs","tools/intent-trace.mjs"],
//  "adr_keyword":"消融","must_reference":["tools/system-lint"]}
// ① retired 列表的路径在本仓任何 md/json/toml/yaml 里零残留引用(引用消融物 = 文档漂移)
// ② ADR 库(.adrs/adr.db)必须存在含 adr_keyword 的记录(治理级变更有决策留档)
// 极简文件收集(与 lint.rs collect_globs 同语义,模块内自持防跨模块私有)
fn collect_all(exts: &[&str], out: &mut Vec<String>) {
    fn rec(dir: &Path, exts: &[&str], out: &mut Vec<String>) {
        if let Ok(es) = std::fs::read_dir(dir) {
            for e in es.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with('.') || n == "target" || n == "node_modules" || n.contains("sessions") || n.contains("memory") {
                    continue;
                }
                let p = e.path();
                if p.is_dir() {
                    rec(&p, exts, out);
                } else if exts.iter().any(|x| n.ends_with(x)) {
                    out.push(p.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    rec(Path::new("."), exts, out);
}

pub(super) fn adr_governance(rel: &Value, out: &mut Vec<String>) {
    let retired: Vec<String> = rel
        .get("retired")
        .and_then(|r| r.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_default();
    // 残留引用扫描(md/json/toml/yaml 文本面,跳 sessions/memory/.git)。
    // adr.db 存在性面已退役(2026-12-04 用户裁定:决策内容迁 brain-md vault,
    // 引擎不管 db 存在性;残留引用扫描保留防旧文档引用 adr 命令)。
    if retired.is_empty() {
        return;
    }
    let mut files: Vec<String> = Vec::new();
    collect_all(&[".md", ".json", ".toml", ".yaml", ".yml", "justfile", "Justfile"], &mut files);
    let excludes: Vec<String> = rel
        .get("scan_exclude")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|s| s.as_str()).map(String::from).collect())
        .unwrap_or_default();
    for f in &files {
        if f.contains("sessions") || f.contains("memory") || f.contains("migrated-archive") {
            continue;
        }
        if excludes.iter().any(|x| f.contains(x.as_str())) {
            continue;
        }
        let Ok(body) = std::fs::read_to_string(f) else { continue };
        for r in &retired {
            if body.contains(r.as_str()) {
                out.push(format!("relations/adr_governance: {f} 仍引用已消融的 {r}(文档漂移)"));
            }
        }
    }
}

// code_anchor:需求→代码映射的机械验——验收形态写成 ast-grep 结构模式,
// lint 时跑仓验命中数(零命中 = 验收失败;结构匹配,文本误报在 AST 层消失)。
// 声明形:
// {"kind":"code_anchor","why":"决策笔记验收形态",
//  "anchors":[{"pattern":"telemetry::start($NAME)","lang":"rust",
//              "paths":["crates/**"],"min_hits":5}]}
// ast-grep 是外部门(同 alint 模式):binary 缺位警不阻门。
pub(super) fn code_anchor(rel: &Value, out: &mut Vec<String>) {
    let Some(anchors) = rel.get("anchors").and_then(|a| a.as_array()) else { return };
    if anchors.is_empty() {
        return;
    }
    for a in anchors {
        let pattern = a.get("pattern").and_then(|p| p.as_str()).unwrap_or("");
        let lang = a.get("lang").and_then(|l| l.as_str()).unwrap_or("rust");
        let min = a.get("min_hits").and_then(|m| m.as_u64()).unwrap_or(1) as usize;
        let paths: Vec<String> = a
            .get("paths")
            .and_then(|p| p.as_array())
            .map(|p| p.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_else(|| vec![".".into()]);
        if pattern.is_empty() {
            continue;
        }
        let mut cmd = std::process::Command::new("ast-grep");
        cmd.arg("-p").arg(pattern).arg("--lang").arg(lang).arg("--json");
        for p in &paths {
            cmd.arg(p);
        }
        let Ok(o) = cmd.output() else {
            eprintln!("  warn: ast-grep 未装(装:scoop install main/ast-grep 或 cargo install ast-grep);code_anchor 面跳过");
            return;
        };
        if !o.status.success() {
            let err = String::from_utf8_lossy(&o.stderr);
            if err.contains("not found") || err.contains("无法") {
                eprintln!("  warn: ast-grep 不在 PATH;code_anchor 面跳过");
                return;
            }
            out.push(format!(
                "relations/code_anchor: 模式 `{pattern}` 执行失败(ast-grep):{}",
                err.lines().next().unwrap_or("?")
            ));
            continue;
        }
        let s = String::from_utf8_lossy(&o.stdout);
        let hits = s.matches("\"text\"").count(); // JSON 输出每命中一节点
        if hits < min {
            out.push(format!(
                "relations/code_anchor: 模式 `{pattern}` 命中 {hits} < 要求 {min}(验收形态缺锚——需求未落地或映射错位)"
            ));
        }
    }
}

// md_governance:项目稳定约束——仓内 md 文件集合 ⊆ 白名单。
// 声明形(lint 与 hook md-guard 同源同数据,单一事实源):
// {"kind":"md_governance","allow":["README.md","CHANGELOG.md","CLAUDE.md",
//   "AGENTS.md","docs/**",".claude/rules/*.md"],"exclude":["docs/vendor/**"]}
// 匹配语义:路径正斜杠归一后,任一 allow glob 命中即白;exclude 目录段命中即跳
// (第三方 README 等存量豁免显式走 exclude,不养 baseline 账)。
// glob 形判例(herdr-ccoe 狗粮 2026-12-04):段是精确匹配,"tools" 不覆盖
// tools/README.md——目录覆盖须写 "tools/**";多实例 README 用 "README*"
// 前缀形 + 逐目录显式列(如 "ccoe_cli/README*")。
pub(super) fn md_governance(rel: &Value, out: &mut Vec<String>) {
    let allow: Vec<String> = rel
        .get("allow")
        .and_then(|a| a.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_default();
    if allow.is_empty() {
        return; // 无声明 = 门未启用(hook 侧同判:no-op)
    }
    let exclude: Vec<String> = rel
        .get("exclude")
        .and_then(|e| e.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(String::from).collect())
        .unwrap_or_default();
    let mut files: Vec<String> = Vec::new();
    collect_all(&[".md"], &mut files);
    for f in files {
        // collect_all 从 "." 起走产出 "./x" 形;glob 声明面是无 "./" 相对形——归一
        let f = f.strip_prefix("./").unwrap_or(&f);
        if exclude.iter().any(|x| glob_match(x, &f)) {
            continue;
        }
        if !allow.iter().any(|x| glob_match(x, &f)) {
            out.push(format!(
                "relations/md_governance: {f} 不在白名单(项目管理类 md 归宿:brain-md vault,brainmd skill;常规面 README/CHANGELOG/CLAUDE.md/AGENTS.md;白名单配 .claude/evo.json lint.relations md_governance.allow)"
            ));
        }
    }
}

// 极简 glob:支持 `**/` 前缀(任意深度)、路径段 `*`(单段任意)、`?`(单字符)。
// 无外部依赖,与 evo.json 声明面形一致。
pub(crate) fn glob_match_pub(pat: &str, path: &str) -> bool {
    glob_match(pat, path)
}

pub(crate) fn glob_match(pat: &str, path: &str) -> bool {
    // `dir/**` 与 `dir/**/*.md` 等:先剥 ** 转段匹配
    let pat_segs: Vec<&str> = pat.split('/').collect();
    let path_segs: Vec<&str> = path.split('/').collect();
    segs_match(&pat_segs, &path_segs)
}

fn segs_match(pat: &[&str], path: &[&str]) -> bool {
    match pat.first() {
        None => path.is_empty(),
        Some(&"**") => {
            // ** 吃零段或多段
            if segs_match(&pat[1..], path) {
                return true;
            }
            for i in 1..=path.len() {
                if segs_match(&pat[1..], &path[i..]) {
                    return true;
                }
            }
            false
        }
        Some(p) => {
            if path.is_empty() {
                return false;
            }
            seg_match(p, path[0]) && segs_match(&pat[1..], &path[1..])
        }
    }
}

fn seg_match(pat: &str, s: &str) -> bool {
    if pat == "*" {
        return true;
    }
    match pat.find('*') {
        None => pat == s,
        Some(i) => {
            let (head, tail) = (&pat[..i], &pat[i + 1..]);
            s.len() >= head.len() + tail.len()
                && s.starts_with(head)
                && s.ends_with(tail)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{glob_match, md_governance};
    use serde_json::json;

    #[test]
    fn glob_exact_and_wildcards() {
        assert!(glob_match("README.md", "README.md"));
        assert!(!glob_match("README.md", "docs/x.md"));
        assert!(glob_match("docs/**", "docs/decisions/a/b.md"));
        assert!(!glob_match("docs/**", "src/lib.md"));
        assert!(glob_match(".claude/rules/*.md", ".claude/rules/rust.md"));
        assert!(!glob_match(".claude/rules/*.md", ".claude/rules/sub/deep.md"));
        assert!(glob_match("**/tmp-*.md", "a/b/tmp-1.md"));
        assert!(glob_match("docs/**/*.md", "docs/x.md"));
        // 狗粮判例(herdr-ccoe):目录段精确匹配,"tools" ≠ tools/README.md
        assert!(!glob_match("tools", "tools/README.md"));
        assert!(glob_match("tools/**", "tools/README.md"));
        // README 多实例:前缀形 + 逐目录显式列
        assert!(glob_match("README*", "README.md"));
        assert!(!glob_match("README*", "ccoe_cli/README.md"));
        assert!(glob_match("ccoe_cli/README*", "ccoe_cli/README.md"));
    }

    #[test]
    fn md_gov_allow_and_exclude() {
        let rel = json!({
            "kind": "md_governance",
            "allow": ["README.md", "CHANGELOG.md", "docs/**"],
            "exclude": ["docs/vendor/**"]
        });
        let mut out = vec![];
        // collect_all 从 cwd 扫,单测环境只验证不 panic;真红绿走 glob 层
        md_governance(&rel, &mut out);
        assert!(out.is_empty() || out.iter().all(|o| !o.contains("docs/vendor")));
    }

    #[test]
    fn md_gov_noop_without_decl() {
        // 无 allow = 门未启用,零发现
        let mut out = vec![];
        md_governance(&json!({"kind": "md_governance"}), &mut out);
        assert!(out.is_empty());
    }
}
