// codechi:test rit
use crate::fixture::{refs, state_text, Fixture, ACTOR, ID_A, ORIGIN_FILES, SQUASH_FILES};
use crate::plain_git::{commit, tree};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use join::Receipts;
use land::{land_batch_checked_settling, BatchLandAnswer, LandError};
use oplog::{read_op_log, OpPhase, RefMove};
use std::path::Path;

#[test]
fn integration_behind_origin_lands_on_origin_from_its_old_tip() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let origin = commit(&fx.git, &tree(&fx.git, &ORIGIN_FILES), std::slice::from_ref(&fx.base), "origin moved\n");
    fx.set_branch("main", &origin);
    let answer = land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done);
    assert!(matches!(answer, Ok(BatchLandAnswer::Landed { .. })), "expected Landed, got {answer:?}");
    let BatchLandAnswer::Landed { integration: merge } = answer.unwrap() else { unreachable!() };
    assert_eq!(fx.git.commit_info(&merge).unwrap().parents, vec![origin.clone(), squash.commit.clone()]);
    assert_eq!(fx.branch("integration"), merge);
    assert_eq!(fx.branch("main"), origin);
    let records = read_op_log(&fx.common).unwrap().records;
    assert_eq!(records.iter().map(|r| (r.op_id.as_str(), r.phase)).collect::<Vec<_>>(), vec![(records[0].op_id.as_str(), OpPhase::Intent), (records[0].op_id.as_str(), OpPhase::Done)]);
    assert_eq!(records[1].kind, "land");
    assert_eq!(records[1].moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(fx.base.clone()), new: merge.clone() }]);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &origin, &merge)));
}

#[test]
fn after_origin_resume_from_old_integration_tip_lands_saved_merge() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let origin = commit(&fx.git, &tree(&fx.git, &ORIGIN_FILES), std::slice::from_ref(&fx.base), "origin moved\n");
    fx.set_branch("main", &origin);
    let merge = commit(&fx.git, &tree(&fx.git, &crate::fixture::MERGED_FILES), &[origin.clone(), squash.commit.clone()], "land klmnopqrstuvwxyzklmnopqrstuvwxyz (land)\n");
    std::fs::create_dir_all(fx.common.join("wuji")).unwrap();
    std::fs::write(fx.common.join("wuji").join("landing.json"), state_text(ID_A, &squash.commit, &origin, &merge)).unwrap();
    let answer = land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done);
    assert!(matches!(&answer, Ok(BatchLandAnswer::Landed { integration }) if integration == &merge), "expected Landed at {merge}, got {answer:?}");
    assert_eq!(fx.branch("integration"), merge);
    assert_eq!(fx.branch("main"), origin);
    let records = read_op_log(&fx.common).unwrap().records;
    assert_eq!(records.iter().map(|r| (r.op_id.as_str(), r.phase)).collect::<Vec<_>>(), vec![(records[0].op_id.as_str(), OpPhase::Intent), (records[0].op_id.as_str(), OpPhase::Done)]);
    assert_eq!(records[1].kind, "land");
    assert_eq!(records[1].moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(fx.base.clone()), new: merge.clone() }]);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &origin, &merge)));
}

#[test]
fn integration_at_moved_origin_lands_from_origin() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let origin = fx.move_origin(&ORIGIN_FILES);
    let BatchLandAnswer::Landed { integration: merge } = land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap() else {
        panic!("a clean merge landing must answer Landed");
    };
    assert_eq!(fx.git.commit_info(&merge).unwrap().parents, vec![origin.clone(), squash.commit.clone()]);
    assert_eq!(fx.branch("integration"), merge);
    assert_eq!(fx.branch("main"), origin);
    let records = read_op_log(&fx.common).unwrap().records;
    assert_eq!(records.iter().map(|r| (r.op_id.as_str(), r.phase)).collect::<Vec<_>>(), vec![(records[0].op_id.as_str(), OpPhase::Intent), (records[0].op_id.as_str(), OpPhase::Done)]);
    assert_eq!(records[1].kind, "land");
    assert_eq!(records[1].moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(origin.clone()), new: merge.clone() }]);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &origin, &merge)));
}

#[test]
fn integration_diverged_from_origin_is_refused_without_changes() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let integration = commit(&fx.git, &tree(&fx.git, &[("a.txt", "base\n"), ("i.txt", "integration\n")]), std::slice::from_ref(&fx.base), "integration moved\n");
    fx.set_branch("integration", &integration);
    let origin = commit(&fx.git, &tree(&fx.git, &ORIGIN_FILES), std::slice::from_ref(&fx.base), "origin moved\n");
    fx.set_branch("main", &origin);
    let answer = land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done);
    assert!(matches!(answer, Err(LandError::NoLandingState { origin: ref actual_origin, integration: ref actual_integration }) if actual_origin == &origin && actual_integration == &integration), "expected NoLandingState with both tips, got {answer:?}");
    assert_eq!(fx.branch("integration"), integration);
    assert_eq!(fx.branch("main"), origin);
    assert_eq!(read_op_log(&fx.common).unwrap().records, vec![]);
    assert_eq!(fx.landing_json(), None);
}
