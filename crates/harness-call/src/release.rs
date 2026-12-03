// release:插件版本 bump 四面同步(吸收 alirezarezvani/claude-skills
// bump_plugin_versions.py 范式:一次命令写齐所有声明面,lint 验收对齐)。
// 自省轮产出:README/CHANGELOG/marketplace/plugin.json 各 24 次手工搬运
// 是本仓最大重复劳动面。
// 命令面:harness-call release <name> <new-version> [note]
//   写:plugins/<name>/.claude-plugin/plugin.json(version)
//      .claude-plugin/marketplace.json(该插件条目 version)
//      README.md(插件清单表版本单元格)
//      CHANGELOG.md(<name> 节首插 - **<ver>** — note)
//   不写:描述字段(语义变更手工改,版本机械改)。
use serde_json::Value;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    let (Some(name), Some(ver), note) = (args.first(), args.get(1), args.get(2)) else {
        eprintln!("usage: harness-call release <plugin> <version> [note]");
        return 2;
    };
    if !ver.chars().all(|c| c.is_ascii_digit() || c == '.') || !ver.contains('.') {
        eprintln!("release: 版本须 X.Y.Z 形,得 {ver}");
        return 2;
    }
    let mut touched = 0;

    // 1. plugin.json
    let pj = Path::new("plugins").join(name).join(".claude-plugin/plugin.json");
    let Some(mut m) = crate::util::read_json(&pj) else {
        eprintln!("release: 读不了 {}", pj.display());
        return 1;
    };
    let old = m.get("version").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if old == *ver {
        println!("release: {name} 已是 {ver}(无操作)");
        return 0;
    }
    m["version"] = Value::String(ver.clone());
    write_json(&pj, &m);
    touched += 1;

    // 2. marketplace.json(按 name 定位条目,保留其余字节)
    let mp = Path::new(".claude-plugin/marketplace.json");
    if let Some(mut mk) = crate::util::read_json(mp) {
        if let Some(plugins) = mk.get_mut("plugins").and_then(|p| p.as_array_mut()) {
            for pl in plugins.iter_mut() {
                if pl.get("name").and_then(|n| n.as_str()) == Some(name.as_str()) {
                    pl["version"] = Value::String(ver.clone());
                    touched += 1;
                }
            }
        }
        write_json(mp, &mk);
    }

    // 3. README.md 清单表单元格:| [name](plugins/name/README.md) | <ver> |
    let rd = Path::new("README.md");
    if let Ok(body) = std::fs::read_to_string(rd) {
        let pat = format!("[{name}](plugins/{name}/README.md)");
        // 先从表头行定位版本列(表头含"版本"的格序);无表头/无"版本"列则退内容锚(旧版本格)
        let mut ver_col: Option<usize> = None;
        for line in body.lines() {
            if line.contains("版本") && line.contains('|') {
                for (i, cell) in line.split('|').enumerate() {
                    if cell.contains("版本") {
                        ver_col = Some(i);
                        break;
                    }
                }
                if ver_col.is_some() {
                    break;
                }
            }
        }
        let mut out = String::new();
        for line in body.lines() {
            if line.contains(&pat) {
                let cells: Vec<&str> = line.split('|').collect();
                let mut replaced = false;
                let mut nl = String::new();
                for (i, cell) in cells.iter().enumerate() {
                    if i > 0 {
                        nl.push('|'); // 重建分隔符(split 丢失)
                    }
                    let hit = Some(i) == ver_col
                        || (ver_col.is_none() && !replaced && cell.trim() == old);
                    if hit && !replaced {
                        nl.push_str(" ");
                        nl.push_str(ver);
                        nl.push(' ');
                        replaced = true;
                    } else {
                        nl.push_str(cell);
                    }
                }
                out.push_str(&nl);
                if !replaced {
                    eprintln!("release: README 行含锚点但无版本格(表头无'版本'列且无 {old} 格——表过时?)");
                }
            } else {
                out.push_str(line);
            }
            out.push('\n');
        }
        let _ = std::fs::write(rd, out);
        touched += 1;
    }

    // 4. CHANGELOG.md:## <name> 节首插行(文件不存在则新建——首仓场景)
    let cl = Path::new("CHANGELOG.md");
    let note = note.cloned().unwrap_or_else(|| format!("{old} → {ver}"));
    let entry = entry_for(name, ver, Some(&note));
    let head = format!("## {name}\n");
    let body = std::fs::read_to_string(cl).unwrap_or_default();
    let out = if body.contains(&head) {
        body.replacen(&head, &entry, 1)
    } else {
        // 无节则追加到文末
        format!("{body}\n{entry}")
    };
    let _ = std::fs::write(cl, out);
    touched += 1;

    println!("release: {name} {old} → {ver},同步 {touched} 面(验收:harness-call lint)");
    0
}

fn entry_for(name: &str, ver: &str, note: Option<&str>) -> String {
    let note = note.unwrap_or("").to_string();
    format!("## {name}

- **{ver}** — {note}
")
}

fn write_json(p: &Path, v: &Value) {
    if let Ok(s) = serde_json::to_string_pretty(v) {
        let _ = std::fs::write(p, s + "\n");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn changelog_entry_shape() {
        // note 形:有 note 用 note,无 note 用 old → new
        let with = super::entry_for("demo", "1.1.0", Some("首版"));
        assert!(with.starts_with("## demo

- **1.1.0** — 首版
"));
        let without = super::entry_for("demo", "1.1.0", None);
        assert!(without.starts_with("## demo

- **1.1.0** — 
"));
    }
}
