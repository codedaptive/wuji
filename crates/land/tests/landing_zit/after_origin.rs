// codechi:test zit
use crate::fixture::{state_text, Fixture, ID_A, MERGED_FILES, ORIGIN_FILES, SQUASH_FILES};
use join_memory::JoinMemory;
use land::{BatchLandAnswer, LandError};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, LogOps};
use wuji_types::{OpPhase, RefMove};

#[test]
fn integration_behind_origin_lands_on_origin_from_its_old_tip() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let origin = fx.commit(&ORIGIN_FILES, std::slice::from_ref(&fx.base), "origin moved\n");
    fx.set_branch("main", &origin);
    let BatchLandAnswer::Landed { integration: merge } = fx.land(&log, &join, &squash).unwrap() else { panic!("expected landing") };
    assert_eq!(fx.git.commit_info(&merge).unwrap().parents, vec![origin.clone(), squash.commit.clone()]);
    assert_eq!(fx.branch("integration"), merge);
    assert_eq!(fx.branch("main"), origin);
    let records = log.read_op_log().unwrap().records;
    assert_eq!(records.len(), 2);
    assert_eq!(records[1].phase, OpPhase::Done);
    assert_eq!(records[1].moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(fx.base.clone()), new: merge.clone() }]);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &origin, &merge)));
}

#[test]
fn after_origin_resume_from_old_integration_tip_lands_saved_merge() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let origin = fx.commit(&ORIGIN_FILES, std::slice::from_ref(&fx.base), "origin moved\n");
    fx.set_branch("main", &origin);
    let merge = fx.commit(&MERGED_FILES, &[origin.clone(), squash.commit.clone()], "land klmnopqrstuvwxyzklmnopqrstuvwxyz (land)\n");
    let state = state_text(ID_A, &squash.commit, &origin, &merge);
    fx.write_state(&state);
    assert_eq!(fx.land(&log, &join, &squash).unwrap(), BatchLandAnswer::Landed { integration: merge.clone() });
    assert_eq!(fx.branch("integration"), merge);
    assert_eq!(fx.branch("main"), origin);
    assert_eq!(fx.landing_json(), Some(state));
    let records = log.read_op_log().unwrap().records;
    assert_eq!(records.len(), 2);
    assert_eq!(records[1].moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(fx.base.clone()), new: merge }]);
}

#[test]
fn integration_diverged_from_origin_is_refused_without_changes() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let integration = fx.commit(&[("a.txt", "base\n"), ("i.txt", "integration\n")], std::slice::from_ref(&fx.base), "integration moved\n");
    fx.set_branch("integration", &integration);
    let origin = fx.commit(&ORIGIN_FILES, std::slice::from_ref(&fx.base), "origin moved\n");
    fx.set_branch("main", &origin);
    assert!(matches!(fx.land(&log, &join, &squash), Err(LandError::NoLandingState { origin: actual_origin, integration: actual_integration }) if actual_origin == origin && actual_integration == integration));
    assert_eq!(fx.branch("integration"), integration);
    assert_eq!(fx.branch("main"), origin);
    assert!(log.read_op_log().unwrap().records.is_empty());
    assert_eq!(fx.landing_json(), None);
}
