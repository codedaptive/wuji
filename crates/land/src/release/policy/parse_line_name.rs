use super::match_template::match_template;
use super::LineVersion;

pub(crate) fn parse_line_name(template: &str, name: &str) -> Option<LineVersion> {
    match match_template(template, name, &["major", "minor"])?[..] {
        [major, minor] => Some(LineVersion { major, minor }),
        _ => None,
    }
}
