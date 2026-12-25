use super::parse_full_version::parse_full_version;
use super::FullVersion;

#[test]
fn parse_full_version_rows() {
    let v = |major, minor, patch| Some(FullVersion { major, minor, patch });
    let rows = [
        ("3.2.4", v(3, 2, 4)),
        ("0.10.0", v(0, 10, 0)),
        ("3.2", None),
        ("3.2.4.1", None),
        ("3.02.4", None),
        ("3..4", None),
        ("v3.2.4", None),
        ("3.2.4 ", None),
        ("+3.2.4", None),
        ("", None),
    ];
    for (text, expected) in rows {
        assert_eq!(parse_full_version(text), expected, "{text:?}");
    }
}
