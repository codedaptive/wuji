// codechi:test zut
use super::line_origins;

macro_rules! origin_cases {
    ($( $name:ident: ($base:expr, $versions:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let versions: Vec<(&str, Vec<u8>)> =
                $versions.iter().map(|(commit, bytes): &(&str, &str)| (*commit, bytes.as_bytes().to_vec())).collect();
            let expected: Vec<Option<&str>> = $expected;
            assert_eq!(line_origins($base.as_bytes(), &versions), expected);
        })+
    };
}

origin_cases! {
    line_origins_no_versions_is_base: ("a\nb\n", Vec::<(&str, &str)>::new(), vec![None, None]),
    line_origins_base_line_keeps_none: ("x\ny\n", [("c1", "x\nn\ny\n")], vec![None, Some("c1"), None]),
    line_origins_three_versions: (
        "a\n",
        [("c1", "a\nb\n"), ("c2", "a\nb\nc\n"), ("c3", "a\nB\nc\n")],
        vec![None, Some("c3"), Some("c2")]
    ),
    line_origins_replaced_line_takes_later_commit: (
        "",
        [("c1", "p\nq\n"), ("c2", "p\nQ\n")],
        vec![Some("c1"), Some("c2")]
    ),
    line_origins_deleted_line_is_gone: ("a\nb\nc\n", [("c1", "a\nc\n")], vec![None, None]),
    line_origins_deleted_then_recreated: (
        "a\n",
        [("c1", ""), ("c2", "a\nz\n")],
        vec![Some("c2"), Some("c2")]
    ),
}

#[test]
fn line_origins_numbered_commits() {
    let versions = vec![(7_u32, b"a\nb\n".to_vec()), (9_u32, b"a\nb\nc\n".to_vec())];
    assert_eq!(line_origins(b"b\n", &versions), vec![Some(7), None, Some(9)]);
}
