// codechi:test zut

use super::verb_rows;

#[test]
fn verb_rows_finds_each_matching_row_in_group_order() {
    for (name, expected) in [
        ("folder", vec!["folder", "folder", "landing"]),
        ("status", vec!["agent"]),
        ("unknown-verb", vec![]),
    ] {
        let actual: Vec<_> = verb_rows(name).map(|(group, entry)| {
            assert_eq!(entry.name, name);
            group.key
        }).collect();
        assert_eq!(actual, expected, "{name}");
    }
}
