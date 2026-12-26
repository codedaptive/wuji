// codechi:test zut
use wuji_types::Oid;

use super::save_step_part;
use crate::join::{MoveCause, PendingMove};

type Row<'a> = (&'a str, Option<&'a PendingMove>, Option<&'a str>, &'a [&'a str]);

#[test]
fn with_no_sentence_the_part_says_only_the_finished_move() {
    let finished = PendingMove {
        request_ref: "refs/heads/work-a".to_string(),
        old: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        new: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
        op_id: "op-1".to_string(),
        folder_tree: None,
        cause: MoveCause::Rebase,
    };
    let rows: [Row; 4] = [
        (
            "request, finished move",
            Some(&finished),
            None,
            &["the folder stands at the last rebase's tip: 1111111111111111111111111111111111111111 -> 2222222222222222222222222222222222222222"],
        ),
        (
            "checkout, finished move",
            Some(&finished),
            Some("work-a"),
            &["the folder stands at work-a's tip, where a join moved it: 1111111111111111111111111111111111111111 -> 2222222222222222222222222222222222222222"],
        ),
        ("request, no finished move", None, None, &[]),
        ("checkout, no finished move", None, Some("work-a"), &[]),
    ];
    for (name, finished, checkout, expected) in rows {
        let (lines, fields) = save_step_part(None, finished, checkout);
        assert_eq!(lines, expected, "{name}");
        assert!(fields.is_empty(), "{name}");
    }
}
