use super::parse_tag_version::parse_tag_version;
use super::FullVersion;
use wuji_types::Oid;

pub(crate) fn tags_newest_first(template: &str, refs: &[(Oid, String)]) -> Vec<(FullVersion, String)> {
    let mut tags: Vec<(FullVersion, String)> = refs
        .iter()
        .filter_map(|(_, refname)| {
            let version = parse_tag_version(template, refname.strip_prefix("refs/tags/")?)?;
            Some((version, refname.clone()))
        })
        .collect();
    tags.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    tags
}
