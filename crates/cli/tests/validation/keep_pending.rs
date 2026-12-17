#![cfg(unix)]
// codechi:test rit

use crate::json;
use crate::keep_fixture::{app, assert_finished, killed_keep};

#[test]
fn keep_pending_save_finishes_move_without_a_commit() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "save", "Save the work"]);
    assert_finished(&fx);
    let report = json::check(output, "save", 0, "unchanged");
    assert!(!report.flag("written"));
    assert_eq!(report.text("finished_move_from"), fx.request_tip.as_str());
    assert_eq!(report.text("finished_move_to"), fx.tips[1].as_str());
    assert!(report.lines().lines().any(|line| line == format!("the folder stands at folder keep 2's tip: {} -> {}", fx.request_tip, fx.tips[1])));
}

#[test]
fn keep_pending_join_finishes_move_before_joining() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "join"]);
    assert_finished(&fx);
    json::check(output, "join", 0, "joined");
}

#[test]
fn keep_pending_absorb_finishes_move() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "absorb"]);
    assert_finished(&fx);
    json::check(output, "absorb", 0, "nothing-to-absorb");
}

#[test]
fn keep_pending_resolve_finishes_move() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "resolve"]);
    assert_finished(&fx);
    let report = json::read(output, "resolve", 0);
    assert!(report.lines().contains("nothing to resolve"));
}
