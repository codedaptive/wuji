use super::parse_line_name::parse_line_name;
use super::LineVersion;

#[test]
fn parse_line_name_rows() {
    let v = |major, minor| Some(LineVersion { major, minor });
    let rows = [
        ("develop-{major}.{minor}.x", "develop-1.2.x", v(1, 2)),
        ("develop-{major}.{minor}.x", "develop-10.0.x", v(10, 0)),
        ("develop-{major}.{minor}.x", "develop-01.2.x", None),
        ("develop-{major}.{minor}.x", "develop-1.02.x", None),
        ("develop-{major}.{minor}.x", "develop-1.2.y", None),
        ("develop-{major}.{minor}.x", "develop-1.2.x.y", None),
        ("develop-{major}.{minor}.x", "develop-a.2.x", None),
        ("develop-{major}.{minor}.x", "develop", None),
        ("develop-{major}.{minor}.x", "main", None),
        ("{major}{minor}", "101", v(10, 1)),
        ("{major}-{minor}-{major}", "3-4-3", v(3, 4)),
        ("{major}-{minor}-{major}", "3-4-5", None),
        ("develop-{major}.x", "develop-1.x", None),
        ("{major}.{minor}", "99999999999999999999.1", None),
        ("{major}.{minor}", "18446744073709551615.0", v(u64::MAX, 0)),
    ];
    for (template, name, expected) in rows {
        assert_eq!(parse_line_name(template, name), expected, "{template} {name}");
    }
}
