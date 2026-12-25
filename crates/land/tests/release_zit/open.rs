use crate::fixture::{commit, feature, fixture, pinned, set, CANDIDATE, DEVELOP, POLICY};
use land::{add_release, pinned_next_lines, BranchState, LineVersion, ReleaseAsk, ReleaseOutcome, ReleaseStore, StoreResult, StoreWrite};
use oplog_memory::LogMemory;
use wuji_api::{GitRefs, LogOps};

#[test]
fn new_line_is_opened_then_already_open_without_ref_writes() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let first = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(first.outcome, ReleaseOutcome::Opened);
    let plan = first.plan.unwrap();
    assert_eq!(plan.version, LineVersion { major: 3, minor: 3 });
    assert_eq!(plan.policy_commit, f.policy);
    assert_eq!(plan.remotes, vec!["origin", "backup"]);
    assert_eq!(plan.branches.iter().map(|b| (b.role.as_str(), b.branch.as_str(), &b.start)).collect::<Vec<_>>(), vec![("develop", "develop-3.3.x", &f.base), ("candidate", "candidate-3.3.x", &f.base)]);
    for store in [&f.local, &f.origin, &f.backup] {
        assert_eq!(store.read_ref(DEVELOP).unwrap(), Some(f.base.clone()));
        assert_eq!(store.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    }
    assert_eq!(first.branches.len(), 6);
    assert!(first.branches.iter().all(|b| b.state == BranchState::Created && b.found.as_ref() == Some(&f.base)));
    let records = log.read_valued_log().unwrap();
    assert!(records.records.iter().any(|r| r.record.op_id == first.op_id && r.values.contains(&("release.step".into(), "write".into()))));
    assert!(records.records.iter().any(|r| r.record.op_id == first.op_id && r.values.contains(&("release.ending".into(), "opened".into()))));
    let before = [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/heads/").unwrap());
    let labels = f.local.labels();
    let second = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(second.outcome, ReleaseOutcome::AlreadyOpen);
    assert!(second.line_whole_at_read);
    assert_eq!(second.stores.iter().map(|s| (&s.store, &s.write, s.guarded.len())).collect::<Vec<_>>(), vec![
        (&ReleaseStore::Local, &StoreWrite::NothingToWrite, 0),
        (&ReleaseStore::Remote("origin".into()), &StoreWrite::NothingToWrite, 0),
        (&ReleaseStore::Remote("backup".into()), &StoreWrite::NothingToWrite, 0),
    ]);
    assert_eq!(before, [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/heads/").unwrap()));
    assert_eq!(labels, f.local.labels());
}

#[test]
fn copies_fill_without_moving_present_ahead_branch() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let ahead = commit(&f.local, None, &[f.base.clone()], "ahead");
    set(&f.origin, DEVELOP, &f.base);
    set(&f.origin, CANDIDATE, &f.base);
    set(&f.local, DEVELOP, &ahead);
    let first = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(first.outcome, ReleaseOutcome::Opened);
    assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(ahead.clone()));
    assert_eq!(f.local.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert_eq!(f.backup.read_ref(DEVELOP).unwrap(), Some(f.base.clone()));
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert!(first.branches.iter().any(|b| b.store == ReleaseStore::Local && b.branch == "develop-3.3.x" && b.state == BranchState::Present && b.found == Some(ahead.clone())));
    assert_eq!(add_release(&f.local, &log, &f.refs, &feature()).unwrap().outcome, ReleaseOutcome::AlreadyOpen);
}

#[test]
fn push_guarding_a_present_remote_branch_is_not_whole_at_read() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    set(&f.origin, DEVELOP, &f.base);
    let answer = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    assert_eq!(f.origin.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert!(answer.branches.iter().any(|b| b.store == ReleaseStore::Remote("origin".into()) && b.branch == "develop-3.3.x" && b.state == BranchState::Present));
    assert!(!answer.line_whole_at_read);
    assert_eq!(answer.stores, vec![
        StoreResult { store: ReleaseStore::Local, write: StoreWrite::Written, guarded: vec![] },
        StoreResult { store: ReleaseStore::Remote("origin".into()), write: StoreWrite::Written, guarded: vec!["develop-3.3.x".into()] },
        StoreResult { store: ReleaseStore::Remote("backup".into()), write: StoreWrite::Written, guarded: vec![] },
    ]);
}

#[test]
fn no_ref_write_has_one_end_record_with_no_moves() {
    for case in ["refused", "dry-run", "already-open"] {
        let f = fixture(if case == "refused" { None } else { Some(POLICY) });
        let log = LogMemory::new(&f.local);
        if case == "already-open" {
            assert_eq!(add_release(&f.local, &log, &f.refs, &feature()).unwrap().outcome, ReleaseOutcome::Opened);
        }
        let before = [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap());
        let answer = add_release(&f.local, &log, &f.refs, &land::AddReleaseRequest { dry_run: case == "dry-run", ..feature() }).unwrap();
        match case {
            "refused" => assert!(matches!(answer.outcome, ReleaseOutcome::Policy(_))),
            "dry-run" => assert_eq!(answer.outcome, ReleaseOutcome::DryRun),
            _ => assert_eq!(answer.outcome, ReleaseOutcome::AlreadyOpen),
        }
        assert_eq!(before, [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap()));
        let log_entries = log.read_valued_log().unwrap();
        let records = log_entries.records.iter().filter(|r| r.record.op_id == answer.op_id).collect::<Vec<_>>();
        assert_eq!(records.len(), 2, "{case}");
        assert!(records.iter().all(|r| r.record.moves.is_empty()));
        assert_eq!(records.iter().filter(|r| r.record.phase == wuji_types::OpPhase::Intent).count(), 1);
        let done = records.iter().filter(|r| r.record.phase == wuji_types::OpPhase::Done).collect::<Vec<_>>();
        assert_eq!(done.len(), 1, "{case}");
        assert_eq!(records[0].record.key, records[1].record.key);
        assert!(done[0].values.contains(&("release.step".into(), "end".into())));
        assert!(done[0].values.contains(&("release.ending".into(), case.into())));
    }
}

#[test]
fn numbering_skips_newer_unreachable_tags() {
    for (ask, expected) in [
        (ReleaseAsk::Feature, LineVersion { major: 3, minor: 3 }),
        (ReleaseAsk::Major, LineVersion { major: 4, minor: 0 }),
    ] {
        let f = fixture(Some(POLICY));
        let other = commit(&f.local, None, &[], "unreachable");
        set(&f.local, "refs/tags/v9.9.9", &other);
        let log = LogMemory::new(&f.local);
        let answer = add_release(&f.local, &log, &f.refs, &land::AddReleaseRequest { ask, dry_run: true, ..feature() }).unwrap();
        assert_eq!(answer.outcome, ReleaseOutcome::DryRun);
        let plan = answer.plan.unwrap();
        assert_eq!(plan.version, expected);
        assert!(plan.branches.iter().all(|b| b.start == f.base));
    }
}

#[test]
fn explicit_version_defaults_each_role_to_newest_matching_tag() {
    let f = fixture(Some(POLICY));
    let newer = commit(&f.local, None, &[f.base.clone()], "newest 3.2 patch");
    set(&f.local, "refs/tags/v3.2.8", &newer);
    set(&f.local, "refs/tags/v4.0.0", &f.base);
    let log = LogMemory::new(&f.local);
    let request = land::AddReleaseRequest { ask: ReleaseAsk::Version(LineVersion { major: 3, minor: 2 }), dry_run: true, ..feature() };
    let answer = add_release(&f.local, &log, &f.refs, &request).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::DryRun);
    let plan = answer.plan.unwrap();
    assert_eq!(plan.branches.iter().map(|b| (b.role.as_str(), &b.start)).collect::<Vec<_>>(), vec![("develop", &newer), ("candidate", &newer)]);
}

#[test]
fn from_one_role_leaves_a_defaulted_role_its_own_wording() {
    let mut failures = Vec::new();
    for (case, ask, branch) in [
        ("version", ReleaseAsk::Version(LineVersion { major: 3, minor: 2 }), "candidate-3.2.x"),
        ("feature", ReleaseAsk::Feature, "candidate-3.3.x"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let f = fixture(Some(POLICY));
            let develop = commit(&f.local, None, &[f.base.clone()], "given develop");
            let unrelated = commit(&f.local, None, &[], "unrelated candidate");
            assert_eq!(commit(&f.backup, None, &[], "unrelated candidate"), unrelated);
            set(&f.backup, &format!("refs/heads/{branch}"), &unrelated);
            let log = LogMemory::new(&f.local);
            let request = land::AddReleaseRequest {
                ask,
                from_roles: vec![("develop".into(), develop.to_string())],
                ..feature()
            };
            let answer = add_release(&f.local, &log, &f.refs, &request).unwrap();
            assert_eq!(answer.outcome, ReleaseOutcome::CopyConflict {
                store: ReleaseStore::Remote("backup".into()),
                branch: branch.into(),
                planned: f.base.clone(),
                found: unrelated,
            }, "{case}");
            let candidate = match case {
                "version" => format!("candidate starts at {}, new in this run: no earlier id was found", f.base),
                _ => format!("candidate takes {} from develop", f.base),
            };
            assert_eq!(pinned_next_lines(&answer.next.unwrap()), vec![
                format!("develop takes {} from --from", develop),
                candidate,
            ], "{case}");
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn from_revisions_set_roles_and_refuse_unknown_inputs() {
    for case in ["bare", "override", "unknown-role", "unknown-revision"] {
        let f = fixture(Some(POLICY));
        let other = commit(&f.local, None, &[f.base.clone()], "other start");
        let log = LogMemory::new(&f.local);
        let mut request = land::AddReleaseRequest { from: Some(f.base.to_string()), dry_run: true, ..crate::fixture::version() };
        match case {
            "override" => request.from_roles.push(("candidate".into(), other.to_string())),
            "unknown-role" => request.from_roles.push(("missing".into(), other.to_string())),
            "unknown-revision" => request.from = Some("refs/heads/absent".into()),
            _ => {}
        }
        let answer = add_release(&f.local, &log, &f.refs, &request).unwrap();
        match case {
            "unknown-role" => assert_eq!(answer.outcome, ReleaseOutcome::UnknownRole { role: "missing".into() }),
            "unknown-revision" => assert_eq!(answer.outcome, ReleaseOutcome::UnknownRevision { rev: "refs/heads/absent".into() }),
            _ => {
                assert_eq!(answer.outcome, ReleaseOutcome::DryRun);
                let plan = answer.plan.unwrap();
                let candidate = if case == "override" { &other } else { &f.base };
                assert_eq!(plan.branches.iter().map(|b| (b.role.as_str(), &b.start)).collect::<Vec<_>>(), vec![("develop", &f.base), ("candidate", candidate)]);
            }
        }
    }
}
