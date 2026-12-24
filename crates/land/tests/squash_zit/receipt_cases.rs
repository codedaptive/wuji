// codechi:test zit
use crate::fixture::{made, refs, Fixture, ACTOR, SQUASH_REF, ZONE};
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::{squash_with_commit_hooks_settling, SquashAnswer};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{MergeTreeOutcome, Receipts, Settled};

#[test]
fn squash_with_commit_hooks_settling_reports_settled_receipts() {
    for (also_conflict, matches_receipt) in [(false, true), (true, true), (false, false)] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let base = fx.commit_on(&fx.base, &[("receipts.lock", "base\n")], "base", None);
        let origin_files = if also_conflict { vec![("receipts.lock", "origin\n"), ("f", "origin\n")] } else { vec![("receipts.lock", "origin\n")] };
        let source_files = if also_conflict { vec![("receipts.lock", "zone\n"), ("f", "zone\n")] } else { vec![("receipts.lock", "zone\n")] };
        let origin = fx.commit_on(&base, &origin_files, "origin", None);
        let source = fx.commit_on(&base, &source_files, "zone", Some("r1"));
        fx.set_branch("main", &origin);
        fx.set_branch("zone/land", &source);
        let tree = fx.git.tree_of(&origin).unwrap();
        let answer = if !matches_receipt {
            MergeTreeOutcome::Conflicted { tree, files: vec![PathBuf::from("receipts.lock")] }
        } else if also_conflict {
            MergeTreeOutcome::Conflicted { tree, files: vec![PathBuf::from("f")] }
        } else { MergeTreeOutcome::Clean(tree) };
        let settled = if matches_receipt { vec![PathBuf::from("receipts.lock")] } else { vec![] };
        join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer, settled: settled.clone() })));
        let matcher = |p: &Path| matches_receipt && p == Path::new("receipts.lock");
        let result = squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, None, &Receipts(&matcher)).unwrap();
        assert_eq!(result.settled, settled);
        if !matches_receipt {
            assert_eq!(result.answer, SquashAnswer::Conflicted { files: vec![PathBuf::from("receipts.lock")] });
            assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
        } else if also_conflict {
            assert_eq!(result.answer, SquashAnswer::Conflicted { files: vec![PathBuf::from("f")] });
            assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
        } else {
            let squash = made(result.answer);
            let blob = fx.git.tree_entry(&squash.commit, Path::new("receipts.lock")).unwrap().unwrap();
            assert_eq!(fx.git.object_bytes(&[blob]).unwrap(), vec![b"origin\n".to_vec()]);
        }
    }
}
