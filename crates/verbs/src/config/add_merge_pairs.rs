use super::{add_union_table, Config};

pub fn add_merge_pairs(
    config: &mut Config,
    toml: Option<Result<Vec<(String, String)>, String>>,
) -> Result<(), String> {
    for (file, table) in toml.transpose()?.unwrap_or_default() {
        add_union_table(&mut config.merge, &file, &table)?;
    }
    Ok(())
}
