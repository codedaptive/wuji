// codechi:test zut

use super::restored_lines;

#[test]
fn restored_refs_precede_moved_folders_in_order() {
    let rows = [
        ("op-1", vec![], vec!["the refs are restored as of op op-1"]),
        (
            "op-2",
            vec!["/w/b".into(), "/w/a".into()],
            vec![
                "the refs are restored as of op op-2",
                "moved the folder /w/b to its ref's restored value",
                "moved the folder /w/a to its ref's restored value",
            ],
        ),
    ];
    for (op_id, moved, expected) in rows {
        assert_eq!(restored_lines(op_id, &moved), expected, "{op_id}");
    }
}
