// codechi:test zut
#[test]
fn in_cone() {
    for (path, expected) in [
        ("top", true), ("src/a", true), ("src/deep/c", true), ("src2/b", false), ("other/d", false),
    ] {
        assert_eq!(crate::in_cone::in_cone(&["src".into()], path), expected, "{path}");
    }
}
