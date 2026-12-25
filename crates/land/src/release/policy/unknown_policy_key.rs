use super::branch_tables::branch_tables;
use toml_edit::Item;

pub(crate) fn unknown_policy_key(root: &Item) -> Option<String> {
    root.as_table_like()?.iter().find_map(|(key, item)| match key {
        "version" => None,
        "version_source" => unknown_in(item, "version_source", &["kind", "tag", "path", "key"]),
        "publish" => unknown_in(item, "publish", &["remotes"]),
        "line" => unknown_in_line(item),
        other => Some(other.to_string()),
    })
}

fn unknown_in(item: &Item, prefix: &str, known: &[&str]) -> Option<String> {
    let (key, _) = item.as_table_like()?.iter().find(|(key, _)| !known.contains(key))?;
    Some(format!("{prefix}.{key}"))
}

fn unknown_in_line(item: &Item) -> Option<String> {
    item.as_table_like()?.iter().find_map(|(key, item)| match key {
        "base" => None,
        "branch" => branch_tables(item)?.iter().enumerate().find_map(|(index, table)| {
            let (key, _) = table.iter().find(|(key, _)| !["role", "name"].contains(key))?;
            Some(format!("line.branch[{index}].{key}"))
        }),
        other => Some(format!("line.{other}")),
    })
}
