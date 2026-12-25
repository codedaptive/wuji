use super::parse_full_version::parse_full_version;
use super::FullVersion;
use toml_edit::ImDocument;

pub(crate) fn version_in_toml(text: &str, key: &str) -> Option<FullVersion> {
    let doc = ImDocument::parse(text).ok()?;
    let item = key.split('.').try_fold(doc.as_item(), |item, part| item.as_table_like()?.get(part))?;
    parse_full_version(item.as_str()?)
}
