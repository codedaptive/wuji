use crate::fixture::{commit, fixture, pinned, set, CANDIDATE, DEVELOP, POLICY};
use land::{add_release, releases, BranchState, LineVersion, ReleaseError, ReleaseOutcome, ReleaseStore, StoreResult, StoreWrite};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs, LogOps};

#[test]
fn discovery_names_the_missing_origin_ref() {
    let mut f = fixture(Some(POLICY));
    f.refs.origin_branch = "stable".into();
    assert!(matches!(releases(&f.local, &f.refs),
        Err(ReleaseError::RefMissing { refname }) if refname == "refs/heads/stable"));
}

#[test]
fn pinned_dry_run_distinguishes_complete_stores_from_a_missing_copy() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    for store in [&f.local, &f.origin] {
        set(store, DEVELOP, &f.base);
        set(store, CANDIDATE, &f.base);
    }
    set(&f.backup, DEVELOP, &f.base);
    let mut request = pinned(&f.base, &f.base, &f.policy);
    request.dry_run = true;
    let answer = add_release(&f.local, &log, &f.refs, &request).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::DryRun);
    assert_eq!(answer.stores, vec![
        StoreResult { store: ReleaseStore::Local, write: StoreWrite::NothingToWrite, guarded: vec![] },
        StoreResult { store: ReleaseStore::Remote("origin".into()), write: StoreWrite::NothingToWrite, guarded: vec![] },
        StoreResult { store: ReleaseStore::Remote("backup".into()), write: StoreWrite::NotReached, guarded: vec![] },
    ]);
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), None);
}

#[test]
fn discovery_orders_versions_and_marks_only_the_record_whole() {
    let f = fixture(Some(POLICY));
    set(&f.local, "refs/heads/develop-4.0.x", &f.base);
    set(&f.origin, "refs/heads/develop-4.0.x", &f.base);
    set(&f.origin, DEVELOP, &f.base);
    set(&f.origin, CANDIDATE, &f.base);
    set(&f.backup, "refs/heads/develop-4.0.x", &f.base);
    set(&f.backup, "refs/heads/candidate-4.0.x", &f.base);
    let answer = releases(&f.local, &f.refs).unwrap();
    assert_eq!(answer.policy_commit, f.policy);
    assert_eq!(answer.lines.iter().map(|l| (l.version.clone(), l.whole)).collect::<Vec<_>>(), vec![(LineVersion { major: 4, minor: 0 }, false), (LineVersion { major: 3, minor: 3 }, true)]);
    assert_eq!(answer.lines[0].branches[1].stores.iter().find(|s| s.store == ReleaseStore::Remote("origin".into())).unwrap().id, None);
}

#[test]
fn discovery_reports_holds_record_only_when_objects_are_here_without_fetching() {
    let f = fixture(Some(POLICY));
    let ahead = commit(&f.local, None, &[f.base.clone()], "ahead");
    assert_eq!(commit(&f.backup, None, &[f.base.clone()], "ahead"), ahead);
    let remote_only = commit(&f.origin, None, &[f.base.clone()], "remote only");
    set(&f.origin, DEVELOP, &f.base);
    set(&f.backup, DEVELOP, &ahead);
    set(&f.origin, CANDIDATE, &remote_only);
    set(&f.local, CANDIDATE, &f.base);
    let before = [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap());
    assert!(f.local.commit_info(&remote_only).is_err());
    let answer = releases(&f.local, &f.refs).unwrap();
    let line = answer.lines.iter().find(|line| line.version == LineVersion { major: 3, minor: 3 }).unwrap();
    let develop = line.branches.iter().find(|b| b.role == "develop").unwrap();
    let copy = develop.stores.iter().find(|s| s.store == ReleaseStore::Remote("backup".into())).unwrap();
    assert_eq!(copy.id, Some(ahead));
    assert_eq!(copy.holds_record, Some(true));
    let candidate = line.branches.iter().find(|b| b.role == "candidate").unwrap();
    let local = candidate.stores.iter().find(|s| s.store == ReleaseStore::Local).unwrap();
    assert_eq!(local.id, Some(f.base));
    assert_eq!(local.holds_record, None);
    assert!(f.local.commit_info(&remote_only).is_err());
    assert_eq!(before, [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap()));
}

#[test]
fn dry_run_records_one_end_and_reports_remote_only_commit_unknown() {
    let f = fixture(Some(POLICY));
    let remote_only = commit(&f.origin, None, &[f.base.clone()], "remote only");
    set(&f.origin, DEVELOP, &remote_only);
    let log = LogMemory::new(&f.local);
    let mut request = pinned(&f.base, &f.base, &f.policy);
    request.dry_run = true;
    let before = [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap());
    let labels = f.local.labels();
    let answer = add_release(&f.local, &log, &f.refs, &request).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::DryRun);
    assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Remote("origin".into()) && b.branch == "develop-3.3.x" && b.state == BranchState::Unknown && b.found == Some(remote_only.clone())));
    assert_eq!(before, [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap()));
    assert_eq!(labels, f.local.labels());
    assert!(f.local.commit_info(&remote_only).is_err());
    let records = log.read_valued_log().unwrap();
    assert!(records.records.iter().any(|r| r.record.op_id == answer.op_id && r.values.contains(&("release.ending".into(), "dry-run".into()))));
    assert!(!records.records.iter().any(|r| r.record.op_id == answer.op_id && r.values.contains(&("release.step".into(), "write".into()))));
}
