use wuji_types::MergeRules;

pub(super) fn add_union_table(rules: &mut MergeRules, file: &str, table: &str) -> Result<(), String> {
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
