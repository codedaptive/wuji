// codechi:test zit
use crate::fixture::{state_text, tree, Fixture, ID_A, MERGED_FILES, ORIGIN_FILES, SQUASH_FILES};
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::BatchLandAnswer;
use oplog_memory::LogMemory;
use std::path::PathBuf;
use wuji_api::{GitObjects, LogOps};
use wuji_types::{MergeTreeOutcome, OpPhase, RefMove, Settled};

#[test]
fn a_squash_on_origin_fast_forwards_and_repeats_without_another_op() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let expected = BatchLandAnswer::Landed { integration: squash.commit.clone() };
    assert_eq!(fx.land(&log, &join, &squash).unwrap(), expected);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &fx.base, &squash.commit)));
    let records = log.read_op_log().unwrap().records;
    let last = records.last().unwrap();
    assert_eq!((last.kind.as_str(), last.phase), ("land", OpPhase::Done));
    assert_eq!(last.moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(fx.base.clone()), new: squash.commit.clone() }]);
    assert_eq!(fx.land(&log, &join, &squash).unwrap(), expected);
    assert_eq!(log.read_op_log().unwrap().records, records);
}

#[test]
fn a_squash_behind_a_moved_origin_lands_as_a_merge_commit() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let squash_before = fx.git.commit_info(&squash.commit).unwrap();
    let origin = fx.move_origin(&ORIGIN_FILES);
    let BatchLandAnswer::Landed { integration: merge } = fx.land(&log, &join, &squash).unwrap() else { panic!("expected landing") };
    let info = fx.git.commit_info(&merge).unwrap();
    assert_eq!(info.parents, vec![origin.clone(), squash.commit.clone()]);
    assert_eq!(info.message, "land klmnopqrstuvwxyzklmnopqrstuvwxyz (land)\n");
    assert_eq!(info.tree, tree(&fx.git, &MERGED_FILES));
    assert_eq!(fx.branch("integration"), merge);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &origin, &merge)));
    assert_eq!(fx.git.commit_info(&squash.commit).unwrap(), squash_before);
}

#[test]
fn a_conflicting_squash_moves_nothing_and_writes_no_state() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let squash = fx.squash(&fx.base, &[("a.txt", "squash\n")], ID_A);
    let origin = fx.move_origin(&[("a.txt", "origin\n")]);
    join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer: MergeTreeOutcome::Conflicted { tree: tree(&fx.git, &[("a.txt", "origin\n")]), files: vec![PathBuf::from("a.txt")] }, settled: vec![] })));
    assert_eq!(fx.land(&log, &join, &squash).unwrap(), BatchLandAnswer::Conflicted { files: vec![PathBuf::from("a.txt")] });
    assert_eq!(fx.branch("integration"), origin);
    assert_eq!(fx.landing_json(), None);
    assert!(log.read_op_log().unwrap().records.is_empty());
}
