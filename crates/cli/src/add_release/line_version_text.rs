use land::LineVersion;

pub(crate) fn line_version_text(version: &LineVersion) -> String {
    format!("{}.{}", version.major, version.minor)
}
