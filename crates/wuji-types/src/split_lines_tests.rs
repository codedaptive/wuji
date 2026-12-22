// codechi:test zut
#[test]
fn split_lines() {
    let cases = [
        ("empty_has_no_lines", "", vec![]),
        ("keeps_each_newline", "a\nb\n", vec!["a\n", "b\n"]),
        ("last_without_newline", "a\nb", vec!["a\n", "b"]),
        ("blank_line", "a\n\n", vec!["a\n", "\n"]),
    ];
    for (name, bytes, lines) in cases {
        let expected: Vec<&[u8]> = lines.into_iter().map(str::as_bytes).collect();
        assert_eq!(crate::split_lines(bytes.as_bytes()), expected, "{name}");
    }
}
