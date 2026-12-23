// codechi:test rit
//! Publishing through publish_with_push_judged_recorded (push on, no catch-up) under the empty rule (REQUIRE_NONE). Publish
//! moves the remote and then the local origin, its push intent and done record marked with the remote `origin`; a
//! remote moved by someone else onto a commit that contains expected answers
//! OriginMoved with integration back on the fetched origin and nothing lost, and the same squash lands again; with no
//! landing state there is nothing to publish and the remote is untouched; a push the remote's hook refuses with its
//! main still at expected is PushRefused with the landing still in flight; a push refused after the remote's main
//! moved answers OriginMoved, its push intent closed failed naming what the remote holds. A remote already past the
//! squash with no push intent in the log is published with no push and no publish-push record, and nothing is backed
//! out.

use crate::fixture::{refs, state_text, Fixture, ACTOR, ID_A, PAST_SQUASH_FILES, SQUASH_REF};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use gitio::PushRefusal;
use join::Receipts;
use land::{land_batch_checked_settling, publish_with_push_judged_recorded, BatchLandAnswer, HotfixRefusal, PublishAnswer, PublishError, PublishRecordedError};
use oplog::{read_op_log, OpPhase, OpResult, RefMove};
use std::path::Path;

#[test]
fn publish_moves_the_remote_then_the_local_origin_and_cleans_up() {
    let (fx, squash) = Fixture::landed();
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::Published { origin: squash.commit.clone() });
    assert_eq!(fx.remote_main(), Some(squash.commit.clone()));
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    let records = read_op_log(&fx.common).unwrap().records;
    let phases: Vec<(&str, OpPhase)> = records.iter().map(|record| (record.kind.as_str(), record.phase)).collect();
    assert_eq!(
        phases,
        vec![
            ("land", OpPhase::Intent),
            ("land", OpPhase::Done),
            ("publish-push", OpPhase::Intent),
            ("publish-push", OpPhase::Done),
            ("publish-origin", OpPhase::Intent),
            ("publish-origin", OpPhase::Done),
            ("publish-squash", OpPhase::Intent),
            ("publish-squash", OpPhase::Done),
        ]
    );
    let push_move = vec![RefMove {
        refname: "refs/heads/main".to_string(),
        old: Some(fx.base.clone()),
        new: squash.commit.clone(),
    }];
    assert_eq!(records[2].moves, push_move);
    assert_eq!(records[3].moves, push_move);
    let origin = Some("origin".to_string());
    assert_eq!(
        fx.push_log(),
        vec![(OpPhase::Intent, None, origin.clone()), (OpPhase::Done, Some(OpResult::Moved), origin)]
    );
}

#[test]
fn a_remote_moved_by_someone_else_is_fetched_backed_out_onto_and_lands_again() {
    let (fx, squash) = Fixture::landed();
    let moved = fx.someone_else_pushes("main");
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::OriginMoved { found: moved.clone() });
    assert_eq!(fx.branch("main"), moved);
    assert_eq!(fx.branch("integration"), moved);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.commit_info(&squash.commit).unwrap().parents, vec![fx.base.clone()]);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    assert_eq!(fx.remote_main(), Some(moved.clone()));
    let BatchLandAnswer::Landed { integration: merge } = land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap() else {
        panic!("the same squash must land again on the fetched origin");
    };
    assert_eq!(fx.git.commit_info(&merge).unwrap().parents, vec![moved.clone(), squash.commit.clone()]);
    assert_eq!(fx.branch("integration"), merge);
}

#[test]
fn with_no_landing_state_there_is_nothing_to_publish_and_the_remote_is_untouched() {
    let fx = Fixture::new();
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::NothingToPublish);
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert_eq!(fx.branch("main"), fx.base);
}

#[test]
fn a_push_refused_with_the_remote_still_at_expected_is_push_refused_and_keeps_the_landing() {
    let (fx, squash) = Fixture::landed();
    fx.install_pre_receive("#!/bin/sh\nexit 1\n");
    let result = publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done);
    assert!(
        matches!(
            &result,
            Err(PublishRecordedError::Publish(PublishError::PushRefused { refname, refusal: HotfixRefusal::Push(PushRefusal::Hook) })) if refname == "refs/heads/main"
        ),
        "{result:?}"
    );
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &fx.base, &squash.commit)));
}

#[test]
fn a_remote_moved_while_the_push_was_refused_answers_origin_moved() {
    let (fx, squash) = Fixture::landed();
    let moved = fx.someone_else_pushes("other");
    // The hook runs inside the push's object quarantine, where git refuses ref updates; X is already in the
    // remote's own objects, so the hook leaves the quarantine to move main to X, then declines the push.
    fx.install_pre_receive(&format!(
        "#!/bin/sh\nset -e\nunset GIT_QUARANTINE_PATH GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES\n\
         git update-ref refs/heads/main {moved} {}\nexit 1\n",
        fx.base
    ));
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::OriginMoved { found: moved.clone() });
    assert_eq!(fx.remote_main(), Some(moved.clone()));
    assert_eq!(fx.branch("main"), moved);
    assert_eq!(fx.branch("integration"), moved);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    let origin = Some("origin".to_string());
    let not_moved = OpResult::NotMoved { refs: vec![("refs/heads/main".to_string(), Some(moved.clone()))] };
    assert_eq!(
        fx.push_log(),
        vec![(OpPhase::Intent, None, origin.clone()), (OpPhase::Failed, Some(not_moved), origin)]
    );
}

#[test]
fn a_remote_already_past_new_with_no_open_intent_is_published() {
    let (fx, squash) = Fixture::landed();
    fx.push_remote_main(&squash.commit);
    let past = fx.someone_else_pushes_on(&squash.commit, &PAST_SQUASH_FILES, "main");
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::Published { origin: squash.commit.clone() });
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    assert_eq!(fx.remote_main(), Some(past));
    assert_eq!(fx.push_records(), vec![]);
    let records = read_op_log(&fx.common).unwrap().records;
    let phases: Vec<(&str, OpPhase)> = records.iter().map(|record| (record.kind.as_str(), record.phase)).collect();
    assert_eq!(
        phases,
        vec![
            ("land", OpPhase::Intent),
            ("land", OpPhase::Done),
            ("publish-origin", OpPhase::Intent),
            ("publish-origin", OpPhase::Done),
            ("publish-squash", OpPhase::Intent),
            ("publish-squash", OpPhase::Done),
        ]
    );
}
