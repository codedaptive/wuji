// codechi:test rit
//! status_lines: a stalled move a folder keep left names the keep of attempt k, says the request ref stands at the
//! kept tip and the folder at the request's tip before the keep.

use wuji_types::{Oid, StatusPaths};

use super::{status_lines, StatusState};
use crate::join::{MoveCause, PendingMove};

#[test]
fn a_keeps_stalled_move_names_the_keep_and_both_tips() {
    let state = StatusState {
        zone: "core".to_string(),
        request: "task".to_string(),
        paths: StatusPaths::default(),
        left_out: Vec::new(),
        saved: true,
        refused: Vec::new(),
        zone_moved: false,
        joined: false,
        no_work_yet: false,
        paused: None,
        stalled: Some(PendingMove {
            request_ref: "refs/heads/req/core/task".to_string(),
            old: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
            new: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
            op_id: "op-keep".to_string(),
            folder_tree: None,
            cause: MoveCause::Keep { attempt: 2 },
        }),
        overlaps: Vec::new(),
        gaps: Vec::new(),
    };
    assert_eq!(
        status_lines(&state).last().map(String::as_str),
        Some(
            "folder keep 2's folder move is stalled: refs/heads/req/core/task stands at \
             2222222222222222222222222222222222222222, the folder at 1111111111111111111111111111111111111111"
        )
    );
}
