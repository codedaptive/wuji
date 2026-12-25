use super::parse_tag_version::parse_tag_version;
use super::FullVersion;

#[test]
fn parse_tag_version_rows() {
    let v = |major, minor, patch| Some(FullVersion { major, minor, patch });
    let rows = [
        ("v{major}.{minor}.{patch}", "v3.2.4", v(3, 2, 4)),
        ("v{major}.{minor}.{patch}", "v0.0.0", v(0, 0, 0)),
        ("v{major}.{minor}.{patch}", "v3.2.04", None),
        ("v{major}.{minor}.{patch}", "3.2.4", None),
        ("v{major}.{minor}.{patch}", "v3.2.4-rc1", None),
        ("v{major}.{minor}.{patch}", "v3.2", None),
        ("release/{major}.{minor}.{patch}", "release/1.10.100", v(1, 10, 100)),
        ("v{major}.{minor}", "v3.2", None),
        ("v{major}.{patch}", "v3.4", None),
    ];
    for (template, tag, expected) in rows {
        assert_eq!(parse_tag_version(template, tag), expected, "{template} {tag}");
    }
}
