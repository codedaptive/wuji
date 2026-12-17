#![cfg(unix)]
// codechi:test rit

use crate::json;
use crate::keep_fixture::{app, assert_finished, killed_keep, REQUEST};

#[test]
fn keep_pending_status_reports_stalled_move() {
    let fx = killed_keep(false);
    let report = json::read(app(&fx, &["--json", "status"]), "status", 0);
    assert_eq!(report.text("outcome"), "stalled");
    assert_eq!(report.text("next"), "ccwuji save \"<sentence>\"");
    assert_eq!(report.text("stalled_from"), fx.request_tip.as_str());
    assert_eq!(report.text("stalled_to"), fx.tips[1].as_str());
    assert!(report.lines().lines().any(|line| line == format!("folder keep 2's folder move is stalled: {REQUEST} stands at {}, the folder at {}", fx.tips[1], fx.request_tip)));
}

#[test]
fn keep_pending_undo_finishes_move_before_refusing_foreign_move() {
    let fx = killed_keep(true);
    let output = app(&fx, &["--json", "undo"]);
    assert_finished(&fx);
    json::read(output, "undo", 3);
}

#[test]
fn keep_pending_release_finishes_move() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "--actor", "harness", "folder", "release", fx.request.to_str().unwrap()]);
    assert_finished(&fx);
    json::check(output, "folder", 0, "not-on-partners");
}
