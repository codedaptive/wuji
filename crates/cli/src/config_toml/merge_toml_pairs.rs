use toml_edit::ImDocument;

pub fn merge_toml_pairs(text: &str) -> Result<Vec<(String, String)>, String> {
    let doc = ImDocument::parse(text).map_err(|e| e.to_string())?;
    let merge = doc.get("merge").and_then(|v| v.as_table()).ok_or("expected [merge]")?;
    if doc.len() != 1 || merge.len() != 1 {
        return Err("only merge.union_tables is supported in config.toml".into());
    }
    let tables = merge
        .get("union_tables")
        .and_then(|v| v.as_table_like())
        .ok_or("expected merge.union_tables")?;
    tables
        .iter()
        .map(|(file, table)| {
            let table = table.as_str().ok_or("merge.union_tables needs string values")?;
            Ok((file.to_string(), table.to_string()))
        })
        .collect()
}
