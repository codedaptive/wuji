// codechi:test rit
//! status_next: one state per StatusPhase phase gives its step; a stalled move an undo left is finished by
//! `ccwuji undo`, one a rebase left by `ccwuji join`, one a folder keep left by `ccwuji save`; a saved folder with no work yet is told to make its
//! change, then save, after the stall, the paused join and unsaved work;
//! status_phase_from_status_state_tests holds the whole state table.

use std::path::PathBuf;

use wuji_types::{Oid, PausedJoin, StatusPaths};

use super::{status_next, StatusState};
use crate::join::{MoveCause, PendingMove};

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn state(stalled: bool, paused: bool, saved: bool, joined: bool) -> StatusState {
    StatusState {
        zone: "core".to_string(),
        request: "fix-1".to_string(),
        paths: StatusPaths::default(),
        left_out: Vec::new(),
        saved,
        refused: Vec::new(),
        zone_moved: false,
        joined,
        no_work_yet: false,
        paused: paused.then(|| PausedJoin {
            commit: oid("3333333333333333333333333333333333333333"),
            request_tip: oid("4444444444444444444444444444444444444444"),
            files: vec![PathBuf::from("src/c.rs")],
        }),
        stalled: stalled.then(|| PendingMove {
            request_ref: "refs/heads/req/core/fix-1".to_string(),
            old: oid("1111111111111111111111111111111111111111"),
            new: oid("2222222222222222222222222222222222222222"),
            op_id: "op-1".to_string(),
            folder_tree: None,
            cause: MoveCause::Rebase,
        }),
        overlaps: Vec::new(),
        gaps: Vec::new(),
    }
}

/// One state per phase as (stalled, paused, saved, joined, the answer for that phase), written out.
const ONE_PER_PHASE: [(bool, bool, bool, bool, &str); 5] = [
    (true, true, false, false, "ccwuji join"),
    (false, true, true, true, "ccwuji resolve"),
    (false, false, false, true, "ccwuji save \"<sentence>\""),
    (false, false, true, false, "ccwuji join"),
    (false, false, true, true, "nothing to do: the request is on the zone"),
];

#[test]
fn one_state_per_phase_gives_that_phases_answer() {
    for (stalled, paused, saved, joined, answer) in ONE_PER_PHASE {
        assert_eq!(
            status_next(&state(stalled, paused, saved, joined)),
            answer,
            "stalled {stalled}, paused {paused}, saved {saved}, joined {joined}"
        );
    }
}

/// A stalled state whose move has `cause`, with a paused join and unsaved work that the stall comes before.
fn stalled_by(cause: MoveCause) -> StatusState {
    let mut stalled = state(true, true, false, false);
    stalled.stalled = stalled.stalled.map(|moved| PendingMove { cause, ..moved });
    stalled
}

#[test]
fn a_stalled_move_is_finished_by_the_step_its_cause_names() {
    for (cause, expected) in [
        (MoveCause::Undo, "ccwuji undo"),
        (MoveCause::Absorb, "ccwuji absorb"),
        (MoveCause::UndoAbsorb, "ccwuji undo"),
        (MoveCause::Keep { attempt: 2 }, "ccwuji save \"<sentence>\""),
        (MoveCause::FastForward, "ccwuji join"),
    ] {
        assert_eq!(status_next(&stalled_by(cause)), expected, "{cause:?}");
    }
}

#[test]
fn a_move_a_rebase_left_stalled_is_finished_by_join() {
    assert_eq!(status_next(&stalled_by(MoveCause::Rebase)), "ccwuji join");
}

/// `state(stalled, paused, saved, joined)` with no work yet: the branch still at its base, the folder at its tree.
fn no_work(stalled: bool, paused: bool, saved: bool, joined: bool) -> StatusState {
    StatusState { no_work_yet: true, ..state(stalled, paused, saved, joined) }
}

#[test]
fn a_saved_folder_with_no_work_yet_is_told_to_make_its_change_then_save() {
    assert_eq!(status_next(&no_work(false, false, true, false)), "make your change, then ccwuji save");
}

/// The order of steps: the stall, the paused join and unsaved work come before the no-work step.
#[test]
fn a_stall_a_paused_join_and_unsaved_work_come_before_no_work_yet() {
    assert_eq!(status_next(&no_work(true, true, false, false)), "ccwuji join");
    assert_eq!(status_next(&no_work(false, true, true, false)), "ccwuji resolve");
    assert_eq!(status_next(&no_work(false, false, false, false)), "ccwuji save \"<sentence>\"");
}
