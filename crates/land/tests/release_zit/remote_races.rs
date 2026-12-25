use crate::fixture::{commit, fixture, pinned, set, CANDIDATE, DEVELOP, POLICY};
use crate::scripted::Scripted;
use crate::step::Step;
use land::{add_release, BranchState, ReleaseOutcome, ReleaseStore, StoreWrite};
use oplog_memory::LogMemory;
use wuji_api::{GitRefs, LogOps};
use wuji_types::{OpPhase, OpResult, RefMove};

#[test]
fn late_pin_conflict_keeps_local_writes_and_stops() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let unrelated = commit(&f.origin, None, &[], "unrelated");
    let git = Scripted::new(&f.local, &f.origin, Step::MoveBefore(unrelated.clone()));
    let answer = add_release(&git, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::PinConflict { branch: "develop-3.3.x".into(), pinned: f.base.clone(), found: unrelated.clone() });
    assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(f.base.clone()));
    assert_eq!(f.local.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(unrelated));
    assert_eq!(f.origin.read_ref(CANDIDATE).unwrap(), None);
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), None);
    for branch in ["develop-3.3.x", "candidate-3.3.x"] {
        assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Local && b.branch == branch && b.state == BranchState::Created && b.found == Some(f.base.clone())));
    }
    assert_eq!(answer.stores[0].store, ReleaseStore::Local);
    assert_eq!(answer.stores[0].write, StoreWrite::Written);
    assert!(log.read_valued_log().unwrap().records.iter().any(|r| r.record.op_id == answer.op_id && r.values.contains(&("release.ending".into(), "stopped".into()))));
}

#[test]
fn guarded_sibling_deleted_after_advertisement_is_recreated_next_run() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    set(&f.origin, DEVELOP, &f.base);
    let git = Scripted::new(&f.local, &f.origin, Step::DeleteAfterRead(f.base.clone()));
    let request = pinned(&f.base, &f.base, &f.policy);
    let first = add_release(&git, &log, &f.refs, &request).unwrap();
    assert_eq!(first.outcome, ReleaseOutcome::Opened);
    assert_eq!(*git.events.borrow(), vec!["ls_remote", "delete", "push"]);
    assert!(!first.line_whole_at_read);
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.origin.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    let second = add_release(&git, &log, &f.refs, &request).unwrap();
    assert_eq!(second.outcome, ReleaseOutcome::Opened);
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(f.base));
}

#[test]
fn failed_push_at_every_sent_id_is_present_and_continues() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let git = Scripted::new(&f.local, &f.origin, Step::ErrorAfter);
    let answer = add_release(&git, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    for branch in ["develop-3.3.x", "candidate-3.3.x"] {
        assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Remote("origin".into()) && b.branch == branch && b.state == BranchState::Present && b.found == Some(f.base.clone())));
    }
    assert_eq!(answer.stores[1].store, ReleaseStore::Remote("origin".into()));
    assert_eq!(answer.stores[1].write, StoreWrite::Written);
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), Some(f.base.clone()));
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), Some(f.base));
}

#[test]
fn failed_push_with_changed_read_retries_at_record_descendant() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let ahead = commit(&f.origin, None, &[f.base.clone()], "ahead");
    let git = Scripted::new(&f.local, &f.origin, Step::MoveThenError(ahead.clone()));
    let answer = add_release(&git, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(ahead.clone()));
    assert_eq!(f.origin.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), Some(ahead));
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(f.base));
}

#[test]
fn atomic_collateral_with_changed_read_retries_at_record_descendant() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let ahead = commit(&f.origin, None, &[f.base.clone()], "ahead");
    let git = Scripted::new(&f.local, &f.origin, Step::MoveThenAtomicOnly(ahead.clone()));
    let answer = add_release(&git, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    let marked = log.read_marked_log().unwrap();
    let remote: Vec<_> = marked.records.iter().filter(|r| r.remote.as_deref() == Some("origin")).collect();
    assert_eq!(remote.len(), 4);
    assert_eq!(remote[0].record.phase, OpPhase::Intent);
    assert_eq!(remote[0].record.op_id, answer.op_id);
    assert_eq!(remote[0].record.moves, vec![
        RefMove { refname: DEVELOP.into(), old: None, new: f.base.clone() },
        RefMove { refname: CANDIDATE.into(), old: None, new: f.base.clone() },
    ]);
    assert_eq!(remote[1].record.op_id, answer.op_id);
    assert_eq!(remote[1].record.key, remote[0].record.key);
    assert_eq!(remote[1].record.phase, OpPhase::Failed);
    assert_eq!(remote[1].record.result, Some(OpResult::NotMoved { refs: vec![
        (DEVELOP.into(), Some(ahead.clone())), (CANDIDATE.into(), None),
    ] }));
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(ahead.clone()));
    assert_eq!(f.origin.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), Some(ahead));
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), Some(f.base));
}

#[test]
fn atomic_collateral_without_stale_reads_before_reporting_failure() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let git = Scripted::new(&f.local, &f.origin, Step::AtomicOnly);
    let answer = add_release(&git, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    let marked = log.read_marked_log().unwrap();
    let remote: Vec<_> = marked.records.iter().filter(|r| r.remote.as_deref() == Some("origin")).collect();
    assert_eq!(remote.len(), 2);
    assert_eq!(remote[0].record.phase, OpPhase::Intent);
    assert_eq!(remote[0].record.op_id, answer.op_id);
    assert_eq!(remote[0].record.moves, vec![
        RefMove { refname: DEVELOP.into(), old: None, new: f.base.clone() },
        RefMove { refname: CANDIDATE.into(), old: None, new: f.base.clone() },
    ]);
    assert_eq!(remote[1].record.op_id, answer.op_id);
    assert_eq!(remote[1].record.key, remote[0].record.key);
    assert_eq!(remote[1].record.phase, OpPhase::Failed);
    assert_eq!(remote[1].record.result, Some(OpResult::NotMoved { refs: vec![
        (DEVELOP.into(), None), (CANDIDATE.into(), None),
    ] }));
    assert_eq!(answer.outcome, ReleaseOutcome::PushFailed { remote: "origin".into(), git_line: "atomic push failed".into() });
    assert_eq!(answer.stores[1].write, StoreWrite::Failed { git_line: "atomic push failed".into() });
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.origin.read_ref(CANDIDATE).unwrap(), None);
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), None);
}
