// codechi:test zut

#[test]
fn covered() {
    use crate::covered::covered;
    let paths = ["one".into(), "two/file".into()];
    for (path, expected) in [("one", true), ("one/sub/file", true), ("onex", false),
        ("two", false), ("two/file", true), ("two/files", false)] {
        assert_eq!(covered(Some(&paths), path), expected, "{path}");
        assert!(covered(None, path));
        assert!(!covered(Some(&[]), path));
    }
}
