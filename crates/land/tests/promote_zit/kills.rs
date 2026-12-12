// codechi:test zit
use crate::fixture::{protected, refs, Fixture, ACTOR};
use gitio::Git;
use land::{promote, Promoted};
use oplog::{read_marked_log, recover, OpPhase};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint};

#[test]
fn killed_after_push_recovers_without_a_second_push() {
    let fx = Fixture::new();
    let shim = fx.repo.path.join("kill-shim");
    std::fs::create_dir(&shim).unwrap();
    write_git_path_kill_shim(&shim, 1, KillPoint::Before).unwrap();
    let mut command = test_child("kills::promote_worker").unwrap();
    command.env("WUJI_TEST_REPO", &fx.repo.path).env("WUJI_TEST_COMMIT", fx.c1.as_str()).env("PATH", path_with_first(&shim));
    let output = run_with_kill_gate(&mut command, &fx.repo.path).unwrap();
    assert_eq!(output.status.signal(), Some(9), "stdout: {} stderr: {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert_eq!(fx.remote_tip(), Some(fx.c1.clone()));
    assert_eq!(fx.local(), None);
    let records = read_marked_log(&fx.common).unwrap().records;
    let push: Vec<_> = records.iter().filter(|r| r.record.kind == "promote-push").map(|r| (r.record.phase, r.remote.as_deref())).collect();
    assert_eq!(push, vec![(OpPhase::Intent, Some("origin")), (OpPhase::Done, Some("origin"))]);
    recover(&fx.git, &fx.common).unwrap();
    assert_eq!(fx.promote(&fx.c1).unwrap(), Promoted::Moved { from: None, to: fx.c1.clone(), pushed: false });
    assert_eq!(fx.local(), Some(fx.c1.clone()));
    assert_eq!(fx.remote_tip(), Some(fx.c1.clone()));
    assert_eq!(fx.records().iter().filter(|r| r.kind == "promote-push" && r.phase == OpPhase::Intent).count(), 1);
}

#[test]
#[ignore = "subprocess entry point"]
fn promote_worker() {
    let git = Git::new(PathBuf::from(std::env::var("WUJI_TEST_REPO").unwrap()));
    let commit = std::env::var("WUJI_TEST_COMMIT").unwrap();
    let answer = promote(&git, &refs(), &protected(), "candidate", &commit, ACTOR);
    panic!("worker returned without being killed: {answer:?}");
}
