// codechi:test rit
//! Mixed-setting repeats: an open push intent refuses push-off; a push-off run killed after moving the local
//! origin finishes with push on without pushing (unix only). Both use throwaway local and remote repositories.

use crate::fixture::{refs, Fixture, ACTOR, OPEN_PUSH_OP_ID, SQUASH_REF};
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use land::{publish_with_push_judged_recorded, PublishAnswer, PublishError, PublishOutcome, PublishRecordedError};
use oplog::{read_op_log, OpPhase};
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
use {
    gitio::Git,
    oplog::recover,
    std::os::unix::process::ExitStatusExt,
    std::path::PathBuf,
    testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint},
};

#[test]
fn open_push_intent_refuses_push_off_then_push_on_finishes() {
    let (fx, squash) = Fixture::landed();
    fx.open_push_intent(&squash.commit);
    let landing = fx.landing_json();
    assert!(landing.is_some());
    let records = read_op_log(&fx.common).unwrap().records.len();

    let result = publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, false, false, Some(&REQUIRE_NONE)).map(require_publish_done);
    assert!(matches!(&result, Err(PublishRecordedError::Publish(PublishError::PushIntent { op_id, phase: OpPhase::Intent }))
        if op_id == OPEN_PUSH_OP_ID), "{result:?}");
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), landing);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    assert_eq!(read_op_log(&fx.common).unwrap().records.len(), records);
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));

    assert_eq!(
        publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap(),
        PublishOutcome { answer: PublishAnswer::Published { origin: squash.commit.clone() }, pushed: true }
    );
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.remote_main(), Some(squash.commit));
}

// Windows lacks a signal and a git shim script.
#[cfg(unix)]
#[test]
fn push_off_killed_after_origin_move_finishes_push_on_without_push() {
    let (fx, squash) = Fixture::landed();
    let shim = fx.repo.path.join("kill-shim");
    std::fs::create_dir(&shim).unwrap();
    // Push off runs no push, so the first update-ref is publish-origin's move of the local origin.
    write_git_path_kill_shim(&shim, 1, KillPoint::After).unwrap();
    let mut command = test_child("repeats::push_off_worker").unwrap();
    command.env("WUJI_TEST_REPO", &fx.repo.path).env("PATH", path_with_first(&shim));
    let output = run_with_kill_gate(&mut command, &fx.repo.path).unwrap();
    assert_eq!(output.status.signal(), Some(9), "worker was not killed after update-ref: {output:?}");
    assert_eq!(fx.branch("main"), squash.commit);
    assert!(fx.landing_json().is_some());
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert!(fx.push_log().is_empty());

    recover(&fx.git, &fx.common).unwrap();
    assert_eq!(
        publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap(),
        PublishOutcome { answer: PublishAnswer::Published { origin: squash.commit.clone() }, pushed: false }
    );
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert!(fx.push_log().is_empty());
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
}

// Windows lacks a signal and a git shim script.
#[cfg(unix)]
#[test]
#[ignore = "SIGKILL subprocess entry point; run by the push-off kill case"]
fn push_off_worker() {
    let git = Git::new(PathBuf::from(std::env::var("WUJI_TEST_REPO").unwrap()));
    let answer = publish_with_push_judged_recorded(&git, &refs(), "worker@host", false, false, Some(&REQUIRE_NONE)).map(require_publish_done);
    panic!("the crash shim returned without killing publish: {answer:?}");
}
