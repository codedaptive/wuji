use super::tags_newest_first::tags_newest_first;
use super::FullVersion;
use wuji_types::Oid;

#[test]
fn tags_newest_first_rows() {
    let id = Oid::parse(&"a".repeat(40)).unwrap();
    let refs = |names: &[&str]| names.iter().map(|name| (id.clone(), name.to_string())).collect::<Vec<_>>();
    let v = |major, minor, patch, name: &str| (FullVersion { major, minor, patch }, name.to_string());
    let rows = [
        (
            "v{major}.{minor}.{patch}",
            refs(&["refs/tags/v3.2.4", "refs/tags/v3.10.0", "refs/tags/v3.2.10", "refs/tags/v1.0.0"]),
            vec![
                v(3, 10, 0, "refs/tags/v3.10.0"),
                v(3, 2, 10, "refs/tags/v3.2.10"),
                v(3, 2, 4, "refs/tags/v3.2.4"),
                v(1, 0, 0, "refs/tags/v1.0.0"),
            ],
        ),
        (
            "v{major}.{minor}.{patch}",
            refs(&["refs/tags/v2.0.0-rc1", "refs/tags/latest", "refs/heads/v9.9.9", "refs/tags/v2.0.0"]),
            vec![v(2, 0, 0, "refs/tags/v2.0.0")],
        ),
        (
            "{major}.{minor}.{patch}",
            refs(&["refs/tags/b/1.0.0", "refs/tags/1.0.0", "refs/tags/0.9.9"]),
            vec![v(1, 0, 0, "refs/tags/1.0.0"), v(0, 9, 9, "refs/tags/0.9.9")],
        ),
        ("v{major}.{minor}.{patch}", refs(&[]), vec![]),
    ];
    for (template, refs, expected) in rows {
        assert_eq!(tags_newest_first(template, &refs), expected, "{refs:?}");
    }
}
