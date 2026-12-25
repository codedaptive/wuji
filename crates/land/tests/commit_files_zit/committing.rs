// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, ID, RECEIPT};
use join_memory::JoinMemory;
use land::{back_out, commit_files_with_commit_hooks, land_batch_checked_settling, BackOutAnswer};
use oplog_memory::LogMemory;
use snapshot_memory::SnapshotMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, LogOps};
use wuji_types::{BatchLandAnswer, ChangeId, CommitFilesAnswer, CommitPathsOutcome, EvidenceChecked, EvidenceRule, OpPhase, Receipts, RefMove, Squash};

#[test]
fn commit_files_records_the_returned_commit() {
    let fx = Fixture::new();
    fx.landed();
    let log = LogMemory::new(&fx.git);
    let snapshot = SnapshotMemory::new();
    let commit = fx.git.commit_tree(&fx.tree, std::slice::from_ref(&fx.squash), "receipt\n", None, None).unwrap();
    snapshot.answer_commit_paths(Ok(CommitPathsOutcome::Committed { commit: commit.clone(), tree: fx.tree.clone() }));
    let answer = commit_files_with_commit_hooks(&fx.git, &log, &snapshot, &fx.fs, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap();
    assert_eq!(answer, CommitFilesAnswer::Committed { commit: commit.clone() });
    assert_eq!(fx.branch("integration"), commit);
    assert_eq!(fx.state(), Some(fx.state_text(&commit)));
    let records = log.read_op_log().unwrap().records;
    assert_eq!(records.iter().map(|r| r.phase).collect::<Vec<_>>(), vec![OpPhase::Intent, OpPhase::Done]);
    assert_eq!(records[1].kind, "land-commit-files");
    assert_eq!(records[1].moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(fx.squash.clone()), new: commit }]);
}

#[test]
fn commit_files_same_leaves_landing_unchanged() {
    let fx = Fixture::new();
    fx.landed();
    let log = LogMemory::new(&fx.git);
    let snapshot = SnapshotMemory::new();
    snapshot.answer_commit_paths(Ok(CommitPathsOutcome::Same));
    let before = fx.state();
    assert_eq!(commit_files_with_commit_hooks(&fx.git, &log, &snapshot, &fx.fs, &refs(), &[PathBuf::from("a.txt")], "same\n", ACTOR).unwrap(), CommitFilesAnswer::Same);
    assert_eq!(fx.branch("integration"), fx.squash);
    assert_eq!(fx.state(), before);
    assert!(log.read_op_log().unwrap().records.is_empty());
}

#[test]
fn back_out_drops_the_landing_and_named_commit() {
    let fx = Fixture::new();
    fx.landed();
    let log = LogMemory::new(&fx.git);
    let snapshot = SnapshotMemory::new();
    let commit = fx.git.commit_tree(&fx.tree, std::slice::from_ref(&fx.squash), "receipt\n", None, None).unwrap();
    snapshot.answer_commit_paths(Ok(CommitPathsOutcome::Committed { commit: commit.clone(), tree: fx.tree.clone() }));
    assert_eq!(commit_files_with_commit_hooks(&fx.git, &log, &snapshot, &fx.fs, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap(), CommitFilesAnswer::Committed { commit });
    assert_eq!(back_out(&fx.git, &log, &fx.fs, &refs(), ACTOR).unwrap(), BackOutAnswer::BackedOut { change_id: ChangeId::parse(ID).unwrap() });
    assert_eq!(fx.branch("integration"), fx.base);
    assert_eq!(fx.state(), None);
}

#[test]
fn append_after_commit_files_uses_the_named_commit_as_parent() {
    let fx = Fixture::new();
    fx.landed();
    let log = LogMemory::new(&fx.git);
    let snapshot = SnapshotMemory::new();
    let join = JoinMemory::new(&fx.git);
    let commit = fx.git.commit_tree(&fx.tree, std::slice::from_ref(&fx.squash), "receipt\n", None, None).unwrap();
    snapshot.answer_commit_paths(Ok(CommitPathsOutcome::Committed { commit: commit.clone(), tree: fx.tree.clone() }));
    assert_eq!(commit_files_with_commit_hooks(&fx.git, &log, &snapshot, &fx.fs, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap(), CommitFilesAnswer::Committed { commit: commit.clone() });
    let id = "zyxwvutsrqponmlkzyxwvutsrqponmlk";
    let message = format!("other squash\n\nWuji-Change-Id: {id}\nWuji-Zone: other\nWuji-Request: r1\n");
    let second = Squash {
        commit: fx.git.commit_tree(&fx.tree, std::slice::from_ref(&fx.base), &message, None, None).unwrap(),
        change_id: ChangeId::parse(id).unwrap(), source: fx.base.clone(), requests: vec!["r1".into()],
    };
    let rule = EvidenceRule { land: vec![], publish: vec![] };
    let result = land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &second, ACTOR, Some(&rule), &Receipts(&|_: &Path| false)).unwrap();
    let EvidenceChecked::Done(BatchLandAnswer::Landed { integration }) = result.answer else { panic!("expected appended landing") };
    assert_eq!(fx.git.commit_info(&integration).unwrap().parents, vec![commit.clone(), second.commit.clone()]);
    assert_eq!(fx.branch("integration"), integration);
    assert_eq!(fx.state(), Some(format!("{{\"origin_at_start\":\"{}\",\"landings\":[{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{}\",\"integration\":\"{commit}\"}},{{\"change_id\":\"{id}\",\"zone\":\"other\",\"squash\":\"{}\",\"integration\":\"{integration}\"}}]}}\n", fx.base, fx.squash, second.commit)));
}
