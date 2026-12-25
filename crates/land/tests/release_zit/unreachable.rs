use crate::fixture::{commit, error, feature, fixture, pinned, set, unreachable, CANDIDATE, DEVELOP, POLICY};
use land::{add_release, IdSource, LineVersion, PinnedNext, PinnedRole, PlannedBranch, ReleaseError, ReleaseOutcome, ReleasePlan, StoreWrite};
use oplog_memory::LogMemory;
use wuji_api::{GitRefs, LogOps};
use wuji_types::{OpPhase, OpResult};

#[test]
fn add_release_remote_unreachable_rows() {
    let mut failures = Vec::new();
    for (name, site, is_unreachable) in [
        ("line read unreachable", "read", true),
        ("line read other error", "read", false),
        ("scratch fetch unreachable", "fetch", true),
        ("scratch fetch other error", "fetch", false),
        ("push read-back unreachable", "read-back", true),
        ("push read-back other error", "read-back", false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let f = fixture(Some(POLICY));
            let log = LogMemory::new(&f.local);
            let ahead = if site == "fetch" {
                let id = commit(&f.origin, None, &[f.base.clone()], "origin-only descendant");
                set(&f.origin, DEVELOP, &id);
                Some(id)
            } else {
                None
            };
            let failure = if is_unreachable { unreachable() } else { error() };
            match site {
                "read" => f.local.fail_once("ls_remote", failure.clone()),
                "fetch" => f.local.fail_once("fetch_ref", failure.clone()),
                "read-back" => {
                    f.local.fail_once("push_labelled", error());
                    f.local.fail_once_after("ls_remote", 2, failure.clone());
                }
                _ => unreachable!(),
            }
            let result = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy));
            if !is_unreachable {
                match result {
                    Err(ReleaseError::Git(actual)) => assert_eq!(actual, failure),
                    other => panic!("expected unchanged Git error, got {other:?}"),
                }
                if site == "read-back" {
                    let marked = log.read_marked_log().unwrap();
                    let remote: Vec<_> = marked.records.iter().filter(|r| r.remote.as_deref() == Some("origin")).collect();
                    assert_eq!(remote.len(), 2);
                    assert_eq!(remote[0].record.phase, OpPhase::Intent);
                    assert_eq!(remote[1].record.op_id, remote[0].record.op_id);
                    assert_eq!(remote[1].record.key, remote[0].record.key);
                    assert_eq!(remote[1].record.phase, OpPhase::Failed);
                    assert_eq!(remote[1].record.result, Some(OpResult::NotMoved { refs: vec![] }));
                }
                return;
            }
            let answer = result.unwrap();
            assert_eq!(answer.outcome, ReleaseOutcome::RemoteUnreachable { remote: "origin".into() });
            assert_eq!(answer.plan, Some(ReleasePlan {
                version: LineVersion { major: 3, minor: 3 },
                branches: vec![
                    PlannedBranch { role: "develop".into(), branch: "develop-3.3.x".into(), start: f.base.clone() },
                    PlannedBranch { role: "candidate".into(), branch: "candidate-3.3.x".into(), start: f.base.clone() },
                ],
                policy_commit: f.policy.clone(),
                remotes: vec!["origin".into(), "backup".into()],
            }));
            assert_eq!(answer.next, Some(PinnedNext {
                version: LineVersion { major: 3, minor: 3 },
                from: vec![
                    PinnedRole { role: "develop".into(), id: f.base.clone(), source: IdSource::Given },
                    PinnedRole { role: "candidate".into(), id: f.base.clone(), source: IdSource::Given },
                ],
                policy_at: f.policy.clone(),
            }));
            for branch in [DEVELOP, CANDIDATE] {
                assert_eq!(f.local.read_ref(branch).unwrap(), (site == "read-back").then(|| f.base.clone()));
                assert_eq!(f.backup.read_ref(branch).unwrap(), None);
                assert_eq!(f.origin.read_ref(branch).unwrap(), if branch == DEVELOP { ahead.clone() } else { None });
            }
            let ending = if site == "read-back" { "stopped" } else { "refused" };
            assert!(log.read_valued_log().unwrap().records.iter().any(|r| r.record.op_id == answer.op_id
                && r.values.contains(&("release.ending".into(), ending.into()))));
            if site == "read-back" {
                assert_eq!(answer.stores[1].write, StoreWrite::Failed { git_line: "first stderr line".into() });
                assert_eq!(answer.stores[2].write, StoreWrite::NotReached);
                let marked = log.read_marked_log().unwrap();
                let remote: Vec<_> = marked.records.iter().filter(|r| r.remote.as_deref() == Some("origin")).collect();
                assert_eq!(remote.len(), 2);
                assert_eq!(remote[0].record.phase, OpPhase::Intent);
                assert_eq!(remote[0].record.op_id, answer.op_id);
                assert_eq!(remote[1].record.op_id, answer.op_id);
                assert_eq!(remote[1].record.key, remote[0].record.key);
                assert_eq!(remote[1].record.phase, OpPhase::Failed);
                assert_eq!(remote[1].record.result, Some(OpResult::NotMoved { refs: vec![] }));
            }
        });
        if result.is_err() {
            eprintln!("FAIL: {name}");
            failures.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn bare_run_without_plan_leaves_no_next_when_line_read_is_unreachable() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    f.local.fail_once("ls_remote", unreachable());
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::RemoteUnreachable { remote: "origin".into() });
    assert_eq!(answer.plan, None);
    assert_eq!(answer.next, None);
    for store in [&f.local, &f.origin, &f.backup] {
        for branch in [DEVELOP, CANDIDATE] {
            assert_eq!(store.read_ref(branch).unwrap(), None);
        }
    }
}

#[test]
fn unfinished_plan_is_pinned_when_line_read_is_unreachable() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    log.set_unix_now(12345);
    let candidate = commit(&f.local, None, &[f.base.clone()], "candidate B");
    let moved_base = commit(&f.local, None, &[candidate.clone()], "base C");
    f.local.fail_once("push_labelled", error());
    let first = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &candidate, &f.policy)).unwrap();
    assert!(matches!(first.outcome, ReleaseOutcome::PushFailed { .. }));
    let at = log.read_valued_log().unwrap().records.iter()
        .find(|r| r.record.op_id == first.op_id).unwrap().record.at;
    set(&f.local, "refs/heads/develop", &moved_base);
    log.set_unix_now(23456);
    f.local.fail_once("ls_remote", unreachable());
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::RemoteUnreachable { remote: "origin".into() });
    assert_eq!(answer.plan, Some(ReleasePlan {
        version: LineVersion { major: 3, minor: 3 },
        branches: vec![
            PlannedBranch { role: "develop".into(), branch: "develop-3.3.x".into(), start: f.base.clone() },
            PlannedBranch { role: "candidate".into(), branch: "candidate-3.3.x".into(), start: candidate.clone() },
        ],
        policy_commit: f.policy.clone(),
        remotes: vec!["origin".into(), "backup".into()],
    }));
    assert_eq!(answer.next, Some(PinnedNext {
        version: LineVersion { major: 3, minor: 3 },
        from: vec![
            PinnedRole { role: "develop".into(), id: f.base.clone(), source: IdSource::UnfinishedPlan { at } },
            PinnedRole { role: "candidate".into(), id: candidate, source: IdSource::UnfinishedPlan { at } },
        ],
        policy_at: f.policy,
    }));
}
