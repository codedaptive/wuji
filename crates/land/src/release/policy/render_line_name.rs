use super::LineVersion;

pub(crate) fn render_line_name(template: &str, version: &LineVersion) -> String {
    template.replace("{major}", &version.major.to_string()).replace("{minor}", &version.minor.to_string())
}
