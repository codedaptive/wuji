// codechi:test zut
use wuji_types::Oid;

use super::checkout_finished_move_line;
use crate::join::{MoveCause, PendingMove};

#[test]
fn the_line_names_the_branch_and_both_tips() {
    let finished = PendingMove {
        request_ref: "refs/heads/work-a".to_string(),
        old: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        new: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
        op_id: "op-1".to_string(),
        folder_tree: None,
        cause: MoveCause::Rebase,
    };
    assert_eq!(
        checkout_finished_move_line("work-a", &finished),
        "the folder stands at work-a's tip, where a join moved it: 1111111111111111111111111111111111111111 -> 2222222222222222222222222222222222222222"
    );
}
