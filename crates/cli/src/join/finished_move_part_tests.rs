// codechi:test rit
//! finished_move_part: no move is no line and two Null fields; a move is its line and its two tips as text, the
//! line saying whether a rebase, an undo, an absorb or a folder keep put the branch where the folder now stands.

use wuji_types::Oid;

use super::{finished_move_part, MoveCause, PendingMove};
use crate::report::OutValue;

#[test]
fn no_move_is_no_line_and_null_tips() {
    assert_eq!(
        finished_move_part(None),
        (
            Vec::<String>::new(),
            vec![
                ("finished_move_from".to_string(), OutValue::Null),
                ("finished_move_to".to_string(), OutValue::Null),
            ]
        )
    );
}

#[test]
fn a_move_is_its_line_and_its_tips() {
    let moved = PendingMove {
        request_ref: "refs/heads/req/core/fix-1".to_string(),
        old: Oid::parse("1111111111111111111111111111111111111111").expect("a valid oid"),
        new: Oid::parse("2222222222222222222222222222222222222222").expect("a valid oid"),
        op_id: "op-rebase".to_string(),
        folder_tree: None,
        cause: MoveCause::Rebase,
    };
    for (cause, line) in [
        (MoveCause::Absorb, "the folder's index stands at the absorb's tip: 1111111111111111111111111111111111111111 -> 2222222222222222222222222222222222222222"),
        (MoveCause::UndoAbsorb, "the folder's index stands where the undo put the branch back: 1111111111111111111111111111111111111111 -> 2222222222222222222222222222222222222222"),
        (MoveCause::Keep { attempt: 2 }, "the folder stands at folder keep 2's tip: 1111111111111111111111111111111111111111 -> 2222222222222222222222222222222222222222"),
    ] {
        let answer = finished_move_part(Some(&PendingMove { cause, ..moved.clone() }));
        assert_eq!(answer.0, vec![line], "{cause:?}");
        assert_eq!(answer.1, vec![
            ("finished_move_from".to_string(), OutValue::Text("1111111111111111111111111111111111111111".to_string())),
            ("finished_move_to".to_string(), OutValue::Text("2222222222222222222222222222222222222222".to_string())),
        ], "{cause:?}");
    }
    assert_eq!(
        finished_move_part(Some(&moved)),
        (
            vec!["the folder stands at the last rebase's tip: 1111111111111111111111111111111111111111 -> \
                  2222222222222222222222222222222222222222"
                .to_string()],
            vec![
                (
                    "finished_move_from".to_string(),
                    OutValue::Text("1111111111111111111111111111111111111111".to_string())
                ),
                (
                    "finished_move_to".to_string(),
                    OutValue::Text("2222222222222222222222222222222222222222".to_string())
                ),
            ]
        )
    );
}

#[test]
fn an_undos_move_says_the_undo_put_the_branch_back() {
    let moved = PendingMove {
        request_ref: "refs/heads/req/core/fix-1".to_string(),
        old: Oid::parse("2222222222222222222222222222222222222222").expect("a valid oid"),
        new: Oid::parse("1111111111111111111111111111111111111111").expect("a valid oid"),
        op_id: "op-undo".to_string(),
        folder_tree: None,
        cause: MoveCause::Undo,
    };
    assert_eq!(
        finished_move_part(Some(&moved)).0,
        vec!["the folder stands where the undo put the branch back: 2222222222222222222222222222222222222222 -> \
              1111111111111111111111111111111111111111"
            .to_string()]
    );
}
