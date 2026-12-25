use super::match_template::match_template;
use super::FullVersion;

pub(crate) fn parse_tag_version(template: &str, tag: &str) -> Option<FullVersion> {
    match match_template(template, tag, &["major", "minor", "patch"])?[..] {
        [major, minor, patch] => Some(FullVersion { major, minor, patch }),
        _ => None,
    }
}
