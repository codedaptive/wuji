// codechi:test zut
#[test]
fn drop_nested_paths() {
    let cases: [(&str, &[&str], &[&str]); 6] = [
        ("a path under a parent is dropped", &["a", "a/b", "c"], &["a", "c"]),
        ("a sibling prefix is kept", &["a", "ab"], &["a", "ab"]),
        ("equal paths are both kept", &["a", "a"], &["a", "a"]),
        ("a path under a trailing-slash parent is kept", &["a/", "a/b"], &["a/", "a/b"]),
        ("a trailing-slash path under its bare parent is dropped", &["a", "a/"], &["a"]),
        ("the empty list gives empty", &[], &[]),
    ];
    for (case, paths, expected) in cases {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        assert_eq!(crate::drop_nested_paths(&paths), expected, "{case}");
    }
}
