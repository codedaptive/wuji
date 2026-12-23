// codechi:test zut
#[test]
fn in_cone() {
    let src = Some(&[String::from("src")][..]);
    let deep = Some(&[String::from("src/deep")][..]);
    for (sparse, path, expected) in [
        (src, "top", true), (src, "src/a", true), (src, "src/deep/c", true),
        (src, "src2/b", false), (src, "other/d", false),
        (deep, "top", true), (deep, "src/a", true), (deep, "src/deep/c", true),
        (deep, "src/deep/x/y", true), (deep, "src/x/y", false),
        (deep, "other/d", false), (deep, "src2/b", false), (None, "other/d", true),
    ] {
        assert_eq!(crate::in_cone::in_cone(sparse, path), expected, "{sparse:?} {path}");
    }
}
