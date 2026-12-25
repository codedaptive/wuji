use crate::fixture::{commit, error, feature, fixture, pinned, set, version, CANDIDATE, DEVELOP, POLICY};
use land::{add_release, pinned_next_lines, BranchState, ReleaseOutcome, ReleaseStore, StoreResult, StoreWrite};
use oplog_memory::LogMemory;
use wuji_api::{GitRefs, LogOps};
use wuji_types::{GitError, Oid, RefUpdate, UpdateRefsOutcome};

#[test]
fn failed_push_keeps_the_first_stderr_line() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    f.local.fail_once("push_labelled", error());
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::PushFailed { remote: "origin".into(), git_line: "first stderr line".into() });
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(f.base));
    assert_eq!(answer.stores, vec![
        StoreResult { store: ReleaseStore::Local, write: StoreWrite::Written, guarded: vec![] },
        StoreResult { store: ReleaseStore::Remote("origin".into()), write: StoreWrite::Failed { git_line: "first stderr line".into() }, guarded: vec![] },
        StoreResult { store: ReleaseStore::Remote("backup".into()), write: StoreWrite::NotReached, guarded: vec![] },
    ]);
}

#[test]
fn failed_push_with_no_stderr_gives_the_git_errors_text() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    f.local.fail_once("push_labelled", GitError { args: vec!["push".into()], code: Some(1), stderr: String::new() });
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    let ReleaseOutcome::PushFailed { remote, git_line } = &answer.outcome else { panic!("{:?}", answer.outcome) };
    assert_eq!(remote, "origin");
    assert!(!git_line.is_empty());
    assert_eq!(git_line, "git push: exit code 1: ");
    assert_eq!(answer.stores[1].write, StoreWrite::Failed { git_line: git_line.clone() });
}

#[test]
fn unfinished_plan_stays_pinned_after_base_moves() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    log.set_unix_now(12345);
    let b = commit(&f.local, None, &[f.base.clone()], "candidate B");
    let c = commit(&f.local, None, &[b.clone()], "base C");
    let request = pinned(&f.base, &b, &f.policy);
    f.local.fail_once("push_labelled", error());
    let first = add_release(&f.local, &log, &f.refs, &request).unwrap();
    assert!(matches!(first.outcome, ReleaseOutcome::PushFailed { .. }));
    set(&f.local, "refs/heads/develop", &c);
    set(&f.local, CANDIDATE, &f.base);
    for ask in [version(), feature()] {
        let answer = add_release(&f.local, &log, &f.refs, &ask).unwrap();
        assert_eq!(answer.outcome, ReleaseOutcome::LinePartlyOpen);
        assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Local && b.branch == "candidate-3.3.x" && b.state == BranchState::Stale && b.found.as_ref() == Some(&f.base)));
        let next = answer.next.unwrap();
        assert_eq!(next.policy_at, f.policy);
        assert_eq!(next.from.iter().map(|r| &r.id).collect::<Vec<_>>(), vec![&f.base, &b]);
        assert_eq!(pinned_next_lines(&next), vec![format!("develop keeps {} from the unfinished plan of 12345", f.base), format!("candidate keeps {} from the unfinished plan of 12345", b)]);
    }
    let answer = add_release(&f.local, &log, &f.refs, &request).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    for store in [&f.origin, &f.backup] {
        assert_eq!(store.read_ref(DEVELOP).unwrap(), Some(f.base.clone()));
        assert_eq!(store.read_ref(CANDIDATE).unwrap(), Some(b.clone()));
    }
}

#[test]
fn partly_open_pins_the_policy_at_commit_over_the_plans() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let candidate = commit(&f.local, None, &[f.base.clone()], "candidate B");
    let moved_base = commit(&f.local, None, &[candidate.clone()], "base C");
    f.local.fail_once("push_labelled", error());
    let first = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &candidate, &f.policy)).unwrap();
    assert!(matches!(first.outcome, ReleaseOutcome::PushFailed { .. }));
    let policy = commit(&f.local, Some(POLICY), &[f.policy.clone()], "same policy at a new commit");
    set(&f.local, "refs/heads/develop", &moved_base);
    set(&f.local, CANDIDATE, &f.base);
    let mut request = feature();
    request.policy_at = Some(policy.to_string());
    let answer = add_release(&f.local, &log, &f.refs, &request).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::LinePartlyOpen);
    assert_eq!(answer.next.unwrap().policy_at, policy);
}

#[test]
fn changed_policy_requires_consent_and_preserves_first_plan() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    f.local.fail_once("push_labelled", error());
    assert!(matches!(add_release(&f.local, &log, &f.refs, &feature()).unwrap().outcome, ReleaseOutcome::PushFailed { .. }));
    let changed = POLICY.replace("[\"origin\", \"backup\"]", "[\"backup\", \"origin\"]");
    let new_policy = commit(&f.local, Some(&changed), &[f.policy.clone()], "changed policy");
    set(&f.local, "refs/heads/main", &new_policy);
    let expected = ReleaseOutcome::PolicyChanged { planned_commit: f.policy.clone(), planned_remotes: vec!["origin".into(), "backup".into()], commit: new_policy.clone(), remotes: vec!["backup".into(), "origin".into()] };
    for _ in 0..2 {
        assert_eq!(add_release(&f.local, &log, &f.refs, &feature()).unwrap().outcome, expected);
    }
    let answer = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    assert!(answer.notes.iter().any(|line| line.contains(&f.policy.to_string()) && line.contains(&new_policy.to_string())));
    let mut consent = feature();
    consent.policy_at = Some(new_policy.to_string());
    assert_eq!(add_release(&f.local, &log, &f.refs, &consent).unwrap().outcome, ReleaseOutcome::AlreadyOpen);
}

#[test]
fn moved_local_copy_stays_ahead_when_pinned_retry_publishes() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    f.local.fail_once("push_labelled", error());
    assert!(matches!(add_release(&f.local, &log, &f.refs, &feature()).unwrap().outcome, ReleaseOutcome::PushFailed { .. }));
    let ahead = commit(&f.local, None, &[f.base.clone()], "ahead");
    set(&f.local, DEVELOP, &ahead);
    let answer = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(ahead.clone()));
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(f.base.clone()));
    assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Local && b.branch == "develop-3.3.x" && b.state == BranchState::Present && b.found == Some(ahead.clone())));
}

#[test]
fn partly_open_reports_complete_stores_after_read() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    set(&f.local, DEVELOP, &f.base);
    set(&f.local, CANDIDATE, &f.base);
    set(&f.origin, DEVELOP, &f.base);
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::LinePartlyOpen);
    assert_eq!(answer.stores, vec![
        StoreResult { store: ReleaseStore::Local, write: StoreWrite::NothingToWrite, guarded: vec![] },
        StoreResult { store: ReleaseStore::Remote("origin".into()), write: StoreWrite::NotReached, guarded: vec![] },
        StoreResult { store: ReleaseStore::Remote("backup".into()), write: StoreWrite::NotReached, guarded: vec![] },
    ]);
}

#[test]
fn adoption_without_a_plan_names_the_local_and_base_ids() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    set(&f.local, DEVELOP, &f.base);
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::LinePartlyOpen);
    assert_eq!(pinned_next_lines(&answer.next.unwrap()), vec![format!("develop adopts {} from the local copy: no plan for this line is logged in this clone", f.base), format!("candidate takes {} from develop", f.base)]);
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), None);
}

fn behind_or_diverged_copy(diverged: bool) {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let planned = commit(&f.local, None, &[f.base.clone()], "planned");
    let found = if diverged { commit(&f.local, None, &[f.base.clone()], "diverged") } else { f.base.clone() };
    set(&f.local, DEVELOP, &found);
    let answer = add_release(&f.local, &log, &f.refs, &pinned(&planned, &f.base, &f.policy)).unwrap();
    if diverged {
        assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Local && b.branch == "develop-3.3.x" && b.state == BranchState::Divergent && b.found.as_ref() == Some(&found)));
        assert_eq!(answer.outcome, ReleaseOutcome::CopyConflict { store: ReleaseStore::Local, branch: "develop-3.3.x".into(), planned, found });
        assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), None);
    } else {
        assert_eq!(answer.outcome, ReleaseOutcome::Opened);
        assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Local && b.branch == "develop-3.3.x" && b.state == BranchState::Stale));
        assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(planned));
        assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(found));
    }
}

#[test]
fn behind_copy_is_stale() { behind_or_diverged_copy(false); }

#[test]
fn diverged_copy_conflicts() { behind_or_diverged_copy(true); }

fn rewritten_record_conflicts(record_whole: bool) {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    f.local.fail_once_after("push_labelled", 1, error());
    let first = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(first.outcome, ReleaseOutcome::PushFailed { remote: "backup".into(), git_line: "first stderr line".into() });
    for store in [&f.local, &f.origin] {
        assert_eq!(store.read_ref(DEVELOP).unwrap(), Some(f.base.clone()));
        assert_eq!(store.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    }
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), None);
    let unrelated = commit(&f.origin, None, &[], "unrelated rewrite");
    set(&f.origin, DEVELOP, &unrelated);
    if !record_whole {
        assert_eq!(f.origin.update_refs(&[RefUpdate { refname: CANDIDATE.into(), old: Some(f.base.clone()), new: Oid::parse(&"0".repeat(40)).unwrap() }]).unwrap(), UpdateRefsOutcome::Updated);
    }
    let answer = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::PinConflict { branch: "develop-3.3.x".into(), pinned: f.base.clone(), found: unrelated.clone() });
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(unrelated));
    assert_eq!(f.origin.read_ref(CANDIDATE).unwrap(), record_whole.then(|| f.base.clone()));
    for name in [DEVELOP, CANDIDATE] {
        assert_eq!(f.local.read_ref(name).unwrap(), Some(f.base.clone()));
        assert_eq!(f.backup.read_ref(name).unwrap(), None);
    }
}

#[test]
fn rewritten_incomplete_record_stops_before_backup() { rewritten_record_conflicts(false); }

#[test]
fn rewritten_whole_record_stops_before_backup() { rewritten_record_conflicts(true); }

#[test]
fn descendant_record_is_copied_after_partial_publication() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    f.local.fail_once_after("push_labelled", 1, error());
    let first = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(first.outcome, ReleaseOutcome::PushFailed { remote: "backup".into(), git_line: "first stderr line".into() });
    let ahead = commit(&f.origin, None, &[f.base.clone()], "record ahead");
    set(&f.origin, DEVELOP, &ahead);
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), None);
    let answer = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(ahead.clone()));
    assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(f.base.clone()));
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), Some(ahead.clone()));
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Remote("backup".into()) && b.branch == "develop-3.3.x" && b.state == BranchState::Created && b.found == Some(ahead.clone())));
}

#[test]
fn already_open_finishes_plan_before_policy_changes() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    f.local.fail_once("push_labelled", error());
    let first = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert!(matches!(first.outcome, ReleaseOutcome::PushFailed { .. }));
    for store in [&f.origin, &f.backup] {
        set(store, DEVELOP, &f.base);
        set(store, CANDIDATE, &f.base);
    }
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::AlreadyOpen);
    let records = log.read_valued_log().unwrap();
    assert!(records.records.iter().any(|r| r.record.op_id == answer.op_id && r.values.contains(&("release.ending".into(), "already-open".into())) && r.values.contains(&("release.finishes".into(), first.op_id.clone()))));
    let changed = POLICY.replace("[\"origin\", \"backup\"]", "[\"backup\", \"origin\"]");
    let new_policy = commit(&f.local, Some(&changed), &[f.policy.clone()], "changed policy");
    set(&f.local, "refs/heads/main", &new_policy);
    assert_eq!(add_release(&f.local, &log, &f.refs, &feature()).unwrap().outcome, ReleaseOutcome::AlreadyOpen);
}
