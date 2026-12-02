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
            if !body.contains(m.as_str()) {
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
        let has_desc = body.lines().any(|l| l.starts_with("description:"));
        if !has_name || !has_desc {
            out.push(format!("relations/project_skills_shape: {name}/SKILL.md frontmatter 缺 name/description"));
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
