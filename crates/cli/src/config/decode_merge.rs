//! The same repository-relative file to TOML array name mapping in config.json and config.toml.

use super::{take_members, take_name};
use gitio::MergeRules;
use oplog::JsonValue;
use toml_edit::ImDocument;

fn insert(rules: &mut MergeRules, file: &str, table: &str) -> Result<(), String> {
    if file.split('/').any(|part| matches!(part, "" | "." | ".."))
        || file.contains(['\\', '\0', ':'])
        || table.trim().is_empty()
    {
        return Err(format!("invalid merge.union_tables entry {file:?} = {table:?}"));
    }
    if rules.union_tables.insert(file.to_string(), table.to_string()).is_some() {
        return Err(format!("duplicate merge.union_tables file {file:?}"));
    }
    Ok(())
}

pub(super) fn decode_merge(slot: Option<JsonValue>) -> Result<MergeRules, String> {
    let mut rules = MergeRules::default();
    let Some(value) = slot else { return Ok(rules) };
    let [tables] = take_members(value, ["union_tables"], "merge")?;
    let Some(JsonValue::Object(pairs)) = tables else {
        return Err("merge.union_tables needs an object".into());
    };
    for (file, value) in pairs {
        let table = take_name(Some(value), &format!("merge.union_tables.{file}"))?;
        insert(&mut rules, &file, &table)?;
    }
    Ok(rules)
}

pub(crate) fn merge_toml(text: &str, rules: &mut MergeRules) -> Result<(), String> {
    let doc = ImDocument::parse(text).map_err(|e| e.to_string())?;
    let merge = doc.get("merge").and_then(|v| v.as_table()).ok_or("expected [merge]")?;
    if doc.len() != 1 || merge.len() != 1 {
        return Err("only merge.union_tables is supported in config.toml".into());
    }
    let tables = merge
        .get("union_tables")
        .and_then(|v| v.as_table_like())
        .ok_or("expected merge.union_tables")?;
    for (file, table) in tables.iter() {
        insert(
            rules,
            file,
            table.as_str().ok_or("merge.union_tables needs string values")?,
        )?;
    }
    Ok(())
}
