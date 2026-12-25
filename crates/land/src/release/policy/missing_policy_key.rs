use super::branch_tables::branch_tables;
use toml_edit::Item;

pub(crate) fn missing_policy_key(root: &Item) -> Option<String> {
    let has = |table: Option<&Item>, key: &str| table.and_then(|table| table.get(key)).is_some();
    let source = root.get("version_source");
    let Some(kind) = source.and_then(|source| source.get("kind")) else {
        return Some("version_source.kind".to_string());
    };
    let source_keys: &[&str] = match kind.as_str() {
        Some("tags") => &["tag"],
        Some("file") => &["path", "key"],
        _ => &[],
    };
    if let Some(key) = source_keys.iter().find(|key| !has(source, key)) {
        return Some(format!("version_source.{key}"));
    }
    let line = root.get("line");
    if !has(line, "base") {
        return Some("line.base".to_string());
    }
    let tables = line.and_then(|line| line.get("branch")).and_then(branch_tables).filter(|tables| !tables.is_empty());
    let Some(tables) = tables else { return Some("line.branch".to_string()) };
    let missing = tables.iter().enumerate().find_map(|(index, table)| {
        let key = ["role", "name"].into_iter().find(|key| table.get(key).is_none())?;
        Some(format!("line.branch[{index}].{key}"))
    });
    if missing.is_some() {
        return missing;
    }
    (!has(root.get("publish"), "remotes")).then(|| "publish.remotes".to_string())
}
