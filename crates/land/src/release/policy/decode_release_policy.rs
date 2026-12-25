use super::bad_policy::bad_policy;
use super::branch_tables::branch_tables;
use super::line_branch_refusal::line_branch_refusal;
use super::missing_policy_key::missing_policy_key;
use super::unknown_policy_key::unknown_policy_key;
use super::{LineBranch, PolicyRefusal, ReleasePolicy, VersionSource};
use crate::squash::LandRefs;
use toml_edit::{ImDocument, Item};

pub(crate) fn decode_release_policy(text: &str, refs: &LandRefs) -> Result<ReleasePolicy, PolicyRefusal> {
    let doc = ImDocument::parse(text).map_err(|_| bad_policy("", "is not valid TOML"))?;
    let root = doc.as_item();
    match root.get("version") {
        None => return Err(bad_policy("version", "is required")),
        Some(version) if version.as_integer() != Some(1) => return Err(bad_policy("version", "must be 1")),
        Some(_) => {}
    }
    if let Some(key) = unknown_policy_key(root) {
        return Err(bad_policy(key, "is not a policy key"));
    }
    if let Some(key) = missing_policy_key(root) {
        return Err(bad_policy(key, "is required"));
    }
    let source = root.get("version_source");
    let field = |key: &str| source.and_then(|source| source.get(key));
    let version_source = match field("kind").and_then(Item::as_str) {
        Some("tags") if field("path").is_some() => return Err(bad_policy("version_source.path", "is not a policy key")),
        Some("tags") if field("key").is_some() => return Err(bad_policy("version_source.key", "is not a policy key")),
        Some("file") if field("tag").is_some() => return Err(bad_policy("version_source.tag", "is not a policy key")),
        Some("tags") => VersionSource::Tags { tag: text_at(field("tag"), "version_source.tag")? },
        Some("file") => VersionSource::File {
            path: text_at(field("path"), "version_source.path")?,
            key: text_at(field("key"), "version_source.key")?,
        },
        _ => return Err(bad_policy("version_source.kind", "must be tags or file")),
    };
    let line = root.get("line");
    let base = text_at(line.and_then(|line| line.get("base")), "line.base")?;
    let tables = line.and_then(|line| line.get("branch")).and_then(branch_tables).unwrap_or_default();
    let branches = tables
        .iter()
        .enumerate()
        .map(|(index, table)| {
            Ok(LineBranch {
                role: text_at(table.get("role"), &format!("line.branch[{index}].role"))?,
                name: text_at(table.get("name"), &format!("line.branch[{index}].name"))?,
            })
        })
        .collect::<Result<Vec<_>, PolicyRefusal>>()?;
    let remotes = remotes(root.get("publish").and_then(|publish| publish.get("remotes")))?;
    if let Some(refusal) = line_branch_refusal(&branches, &base, refs) {
        return Err(refusal);
    }
    Ok(ReleasePolicy { version_source, base, branches, remotes })
}

fn text_at(item: Option<&Item>, key: &str) -> Result<String, PolicyRefusal> {
    match item {
        None => Err(bad_policy(key, "is required")),
        Some(item) => item.as_str().map(str::to_string).ok_or_else(|| bad_policy(key, "must be a string")),
    }
}

fn remotes(item: Option<&Item>) -> Result<Vec<String>, PolicyRefusal> {
    let wrong = || bad_policy("publish.remotes", "must be a list of strings");
    let names = item
        .and_then(Item::as_array)
        .ok_or_else(wrong)?
        .iter()
        .map(|value| value.as_str().map(str::to_string).ok_or_else(wrong))
        .collect::<Result<Vec<_>, _>>()?;
    if names.is_empty() {
        return Err(bad_policy("publish.remotes", "must be a non-empty list"));
    }
    Ok(names)
}
