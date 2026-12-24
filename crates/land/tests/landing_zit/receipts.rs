// codechi:test zit
use crate::fixture::{refs, tree, Fixture, ACTOR, ID_A};
use crate::require_none::REQUIRE_NONE;
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::{land_batch_checked_settling, BatchLandAnswer, EvidenceChecked};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::GitObjects;
use wuji_types::{MergeTreeOutcome, Receipts, Settled};

#[test]
fn landing_settles_receipts_to_integration() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let squash = fx.squash(&fx.base, &[("a.txt", "base\n"), ("receipts.lock", "squash\n")], ID_A);
    let integration = fx.move_origin(&[("a.txt", "base\n"), ("receipts.lock", "integration\n")]);
    let kept_tree = tree(&fx.git, &[("a.txt", "base\n"), ("receipts.lock", "integration\n")]);
    join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer: MergeTreeOutcome::Conflicted { tree: kept_tree.clone(), files: vec![PathBuf::from("receipts.lock")] }, settled: vec![] })));
    assert_eq!(land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).unwrap().answer, EvidenceChecked::Done(BatchLandAnswer::Conflicted { files: vec![PathBuf::from("receipts.lock")] }));
    assert_eq!(fx.branch("integration"), integration);
    join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer: MergeTreeOutcome::Clean(kept_tree), settled: vec![PathBuf::from("receipts.lock")] })));
    let matcher = |p: &Path| p == Path::new("receipts.lock");
    let result = land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&matcher)).unwrap();
    assert_eq!(result.settled, vec![PathBuf::from("receipts.lock")]);
    let EvidenceChecked::Done(BatchLandAnswer::Landed { integration: landed }) = result.answer else { panic!("expected landing") };
    assert_eq!(fx.branch("integration"), landed);
    let landed_tree = fx.git.tree_of(&landed).unwrap();
    let blob = fx.git.tree_entry(&landed_tree, Path::new("receipts.lock")).unwrap().unwrap();
    assert_eq!(fx.git.object_bytes(&[blob]).unwrap(), vec![b"integration\n".to_vec()]);
}
