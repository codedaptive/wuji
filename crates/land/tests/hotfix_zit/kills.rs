// codechi:test rit
use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR};
use crate::require_none::REQUIRE_NONE;
use gitio::{Git, Oid};
use land::{publish_hotfix_recorded, CheckedPublish, HotfixJudged, HotfixOutcome};
use oplog::{read_marked_log, read_op_log, recover, OpPhase, OpResult};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint};

#[test]
fn killed_between_push_and_local_move_recovers_once() {
    let fx = Fixture::new();
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    let shim = fx.repo.path.join("kill-shim");
    std::fs::create_dir(&shim).unwrap();
    write_git_path_kill_shim(&shim, 1, KillPoint::Before).unwrap();
    let mut command = test_child("kills::hotfix_worker").unwrap();
    command.env("WUJI_TEST_REPO", &fx.repo.path).env("WUJI_TEST_HOTFIX", h.as_str()).env("PATH", path_with_first(&shim));
    let output = run_with_kill_gate(&mut command, &fx.repo.path).unwrap();
    assert_eq!(output.status.signal(), Some(9), "stdout: {}\nstderr: {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert_eq!(fx.remote_main(), h);
    assert_eq!(fx.branch("main"), fx.base);
    let push = || read_marked_log(&fx.common).unwrap().records.into_iter().filter(|r| r.record.kind == "publish-push")
        .map(|r| (r.record.phase, r.record.result, r.remote)).collect::<Vec<_>>();
    let once = vec![(OpPhase::Intent, None, Some("origin".into())),
        (OpPhase::Done, Some(OpResult::Moved), Some("origin".into()))];
    assert_eq!(push(), once);
    recover(&fx.git, &fx.common).unwrap();
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: true, pushed: true })));
    assert_eq!(fx.branch("main"), h);
    assert_eq!(fx.branch("integration"), h);
    assert_eq!(fx.remote_main(), h);
    assert_eq!(push(), once);
    let records = read_op_log(&fx.common).unwrap().records;
    assert_eq!(records.iter().filter(|r| r.kind == "publish-hotfix" && r.phase == OpPhase::Done).count(), 1);
}

#[test]
#[ignore = "child entry point for the kill-gate test"]
fn hotfix_worker() {
    let git = Git::new(PathBuf::from(std::env::var("WUJI_TEST_REPO").unwrap()));
    let h = Oid::parse(&std::env::var("WUJI_TEST_HOTFIX").unwrap()).unwrap();
    let answer = publish_hotfix_recorded(&git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h);
    panic!("kill gate did not stop the worker: {answer:?}");
}
