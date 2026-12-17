// codechi:test rit
//! Judged publishing with an absent, behind, or diverged remote and interrupted catch-up pushes.

use crate::fixture::{refs, state_text, Fixture, ACTOR, ID_A, SQUASH_FILES, SQUASH_REF};
use crate::plain_git::{git_env, plain, tree};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use gitio::Oid;
use join::Receipts;
use land::{
    land_batch_checked_settling, publish_with_push_judged_recorded, BatchLandAnswer, CheckedPublish, PublishAnswer, PublishJudged,
    PublishOutcome, Squash,
};
use oplog::{OpPhase, OpResult, RefMove};
use std::path::Path;
use testkit::{raw_git, RawGitOpts};

// The base is dated 2000-01-01 by the shared fixture; the local history is two weeks newer.
fn landed_with_unpushed(count: usize) -> (Fixture, Vec<Oid>, Squash) {
    let fx = Fixture::new();
    let tree = tree(&fx.git, &crate::fixture::BASE_FILES);
    let mut history = vec![fx.base.clone()];
    for n in 0..count {
        let parent = history.last().unwrap();
        let message = format!("unpushed {n}\n");
        let output = raw_git(
            &fx.repo.path,
            &["commit-tree", tree.as_str(), "-p", parent.as_str()],
            &RawGitOpts {
                stdin: Some(message.into_bytes()),
                env: git_env("2000-01-15T00:00:00+00:00"),
                ..Default::default()
            },
        );
        history.push(Oid::parse(String::from_utf8(output.stdout).unwrap().trim()).unwrap());
    }
    let expected = history.last().unwrap();
    fx.set_ref("refs/heads/main", expected);
    fx.set_ref("refs/heads/integration", expected);
    let squash = fx.squash(expected, &SQUASH_FILES);
    fx.set_ref(SQUASH_REF, &squash.commit);
    assert_eq!(
        land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))
            .map(require_evidence_done)
            .unwrap(),
        BatchLandAnswer::Landed { integration: squash.commit.clone() }
    );
    (fx, history, squash)
}

fn assert_unchanged(fx: &Fixture, expected: &Oid, squash: &Oid, remote: Option<Oid>) {
    assert_eq!(fx.remote_main(), remote);
    assert_eq!(fx.branch("main"), *expected);
    assert_eq!(fx.branch("integration"), *squash);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, squash, expected, squash)));
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.clone()));
    assert!(fx.push_log().is_empty());
}

fn published(new: &Oid) -> PublishJudged {
    PublishJudged::Checked(CheckedPublish::Done(PublishOutcome {
        answer: PublishAnswer::Published { origin: new.clone() },
        pushed: true,
    }))
}

fn behind_then_catch_up(count: usize) {
    let (fx, history, squash) = landed_with_unpushed(count);
    let expected = history.last().unwrap();
    assert_eq!(
        publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).unwrap(),
        PublishJudged::RemoteBehind { found: Some(fx.base.clone()), expected: expected.clone() }
    );
    assert_unchanged(&fx, expected, &squash.commit, Some(fx.base.clone()));
    assert_eq!(
        publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, true, Some(&REQUIRE_NONE)).unwrap(),
        published(&squash.commit)
    );
    assert_eq!(fx.remote_main(), Some(squash.commit.clone()));
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    assert_eq!(fx.remote.commit_info(&squash.commit).unwrap().parents, vec![expected.clone()]);
    for pair in history.windows(2) {
        assert_eq!(fx.remote.commit_info(&pair[1]).unwrap().parents, vec![pair[0].clone()]);
    }
    let records = fx.push_records();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].record.phase, OpPhase::Intent);
    assert_eq!(records[1].record.phase, OpPhase::Done);
    assert_eq!(records[0].record.key, format!("publish-push:origin:refs/heads/main:{}:{}", fx.base, squash.commit));
    assert_eq!(records[0].record.moves, vec![RefMove {
        refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: squash.commit.clone(),
    }]);
}

macro_rules! behind_cases {
    ($( $name:ident: $count:expr ),+ $(,)?) => {$ (
        #[test]
        fn $name() { behind_then_catch_up($count); }
    )+};
}
behind_cases!(behind_three_commits: 3, behind_two_weeks_and_thirty_commits: 30);

#[test]
fn absent_remote_branch_is_created_only_with_catch_up() {
    let (fx, history, squash) = landed_with_unpushed(3);
    let expected = history.last().unwrap();
    plain(&fx.remote.repo, &["update-ref", "-d", "refs/heads/main"], &[]);
    assert_eq!(
        publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).unwrap(),
        PublishJudged::RemoteBehind { found: None, expected: expected.clone() }
    );
    assert_unchanged(&fx, expected, &squash.commit, None);
    assert_eq!(
        publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, true, Some(&REQUIRE_NONE)).unwrap(),
        published(&squash.commit)
    );
    assert_eq!(fx.remote_main(), Some(squash.commit.clone()));
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.landing_json(), None);
    let records = fx.push_records();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].record.key, format!("publish-push:origin:refs/heads/main:absent:{}", squash.commit));
    assert_eq!(records[0].record.moves, vec![RefMove {
        refname: "refs/heads/main".into(), old: None, new: squash.commit.clone(),
    }]);
}

#[test]
fn diverged_remote_is_not_pushed_or_backed_out_with_either_setting() {
    let (fx, history, squash) = landed_with_unpushed(3);
    let expected = history.last().unwrap();
    let found = fx.someone_else_pushes("main");
    for catch_up in [false, true] {
        assert_eq!(
            publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, catch_up, Some(&REQUIRE_NONE)).unwrap(),
            PublishJudged::RemoteDiverged { found: found.clone(), expected: expected.clone() }
        );
        assert_unchanged(&fx, expected, &squash.commit, Some(found.clone()));
    }
}

#[cfg(unix)]
fn killed_catch_up(point: testkit::KillPoint, landed: bool) {
    use land::read_landing_status;
    use std::os::unix::process::ExitStatusExt;
    use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_verb_kill_shim};

    let (fx, history, squash) = landed_with_unpushed(3);
    let expected = history.last().unwrap();
    let shim = fx.repo.path.join("kill-shim");
    std::fs::create_dir(&shim).unwrap();
    write_git_path_verb_kill_shim(&shim, "push", 1, point).unwrap();
    let mut command = test_child("catch_up::push_worker").unwrap();
    command.env("WUJI_TEST_REPO", &fx.repo.path).env("PATH", path_with_first(&shim));
    let output = run_with_kill_gate(&mut command, &fx.repo.path).unwrap();
    assert_eq!(output.status.signal(), Some(9), "worker was not killed: {output:?}");
    assert_eq!(fx.branch("main"), *expected);
    assert_eq!(fx.branch("integration"), squash.commit);
    let remote = if landed { squash.commit.clone() } else { fx.base.clone() };
    assert_eq!(fx.remote_main(), Some(remote.clone()));
    let intent = fx.push_records();
    assert_eq!(intent.len(), 1);
    assert_eq!(intent[0].record.phase, OpPhase::Intent);
    assert_eq!(intent[0].record.key, format!("publish-push:origin:refs/heads/main:{}:{}", fx.base, squash.commit));
    assert_eq!(intent[0].record.moves, vec![RefMove {
        refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: squash.commit.clone(),
    }]);
    let op_id = intent[0].record.op_id.clone();
    assert_eq!(read_landing_status(&fx.git, &refs()).unwrap().unwrap().open_push.unwrap().op_id, op_id);

    let answer = publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).unwrap();
    if landed {
        assert_eq!(answer, published(&squash.commit));
        assert_eq!(fx.push_log(), vec![
            (OpPhase::Intent, None, Some("origin".into())),
            (OpPhase::Done, Some(OpResult::Moved), Some("origin".into())),
        ]);
    } else {
        assert_eq!(answer, PublishJudged::RemoteBehind { found: Some(fx.base.clone()), expected: expected.clone() });
        assert_eq!(fx.branch("main"), *expected);
        assert_eq!(fx.branch("integration"), squash.commit);
        assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, expected, &squash.commit)));
        assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
        assert_eq!(fx.push_log(), vec![
            (OpPhase::Intent, None, Some("origin".into())),
            (OpPhase::Failed, Some(OpResult::NotMoved {
                refs: vec![("refs/heads/main".into(), Some(fx.base.clone()))],
            }), Some("origin".into())),
        ]);
        assert_eq!(
            publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, true, Some(&REQUIRE_NONE)).unwrap(),
            published(&squash.commit)
        );
    }
    assert_eq!(fx.remote_main(), Some(squash.commit.clone()));
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.landing_json(), None);
}

#[cfg(unix)]
#[test]
fn killed_before_catch_up_push_repeat_closes_failed_then_publishes() {
    killed_catch_up(testkit::KillPoint::Before, false);
}

#[cfg(unix)]
#[test]
fn killed_after_catch_up_push_repeat_closes_done_and_publishes() {
    killed_catch_up(testkit::KillPoint::After, true);
}

#[cfg(unix)]
#[test]
#[ignore = "SIGKILL subprocess entry point; run by the catch-up kill cases"]
fn push_worker() {
    let git = gitio::Git::new(std::path::PathBuf::from(std::env::var("WUJI_TEST_REPO").unwrap()));
    let answer = publish_with_push_judged_recorded(&git, &refs(), "worker@host", true, true, Some(&REQUIRE_NONE));
    panic!("the crash shim returned without killing publish: {answer:?}");
}
