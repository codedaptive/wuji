// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, NOT_GUARDED, PAST_SQUASH_FILES, SQUASH_REF};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use join_memory::JoinMemory;
use land::{land_batch_checked_settling, publish_with_push_judged_recorded, BatchLandAnswer, PublishAnswer};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{OpPhase, OpResult, Receipts, RefMove};

#[test]
fn publish_moves_the_remote_then_the_local_origin_and_cleans_up() {
    let (fx, squash) = Fixture::landed();
    let log = LogMemory::new(&fx.git);
    let answer = publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap();
    assert_eq!(answer.answer, PublishAnswer::Published { origin: squash.commit.clone() });
    assert!(answer.pushed);
    assert_eq!(fx.remote_main(), Some(squash.commit.clone()));
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    let records = log.read_op_log().unwrap().records;
    let phases: Vec<_> = records.iter().map(|r| (r.kind.as_str(), r.phase)).collect();
    assert_eq!(phases, vec![("publish-push", OpPhase::Intent), ("publish-push", OpPhase::Done), ("publish-origin", OpPhase::Intent), ("publish-origin", OpPhase::Done), ("publish-squash", OpPhase::Intent), ("publish-squash", OpPhase::Done)]);
    let moved = vec![RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: squash.commit.clone() }];
    assert_eq!(records[0].moves, moved);
    assert_eq!(records[1].moves, moved);
    assert_eq!(fx.push_log(&log), vec![(OpPhase::Intent, None, Some("origin".into())), (OpPhase::Done, Some(OpResult::Moved), Some("origin".into()))]);
}

#[test]
fn a_remote_moved_by_someone_else_is_fetched_and_backed_out_onto() {
    let (fx, squash) = Fixture::landed();
    let log = LogMemory::new(&fx.git);
    let moved = fx.someone_else_pushes("main");
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::OriginMoved { found: moved.clone() });
    assert_eq!(fx.branch("main"), moved);
    assert_eq!(fx.branch("integration"), moved);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.commit_info(&squash.commit).unwrap().parents, vec![fx.base.clone()]);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    assert_eq!(fx.remote_main(), Some(moved.clone()));
    let join = JoinMemory::new(&fx.git);
    let BatchLandAnswer::Landed { integration: merge } = land_batch_checked_settling(
        &fx.git, &log, &join, &fx.fs, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false),
    ).map(require_evidence_done).unwrap() else { panic!("expected landing") };
    assert_eq!(fx.git.commit_info(&merge).unwrap().parents, vec![moved, squash.commit]);
    assert_eq!(fx.branch("integration"), merge);
}

#[test]
fn with_no_landing_state_there_is_nothing_to_publish() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::NothingToPublish);
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert_eq!(fx.branch("main"), fx.base);
}

#[test]
fn a_remote_already_past_new_with_no_open_intent_is_published() {
    let (fx, squash) = Fixture::landed();
    let log = LogMemory::new(&fx.git);
    fx.push_remote_main(&squash.commit);
    let past = fx.someone_else_pushes_on(&squash.commit, &PAST_SQUASH_FILES, "main");
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::Published { origin: squash.commit.clone() });
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    assert_eq!(fx.remote_main(), Some(past));
    assert!(fx.push_records(&log).is_empty());
}
