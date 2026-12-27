// codechi:test zut

use wuji_types::Oid;
use land::{
    AddReleaseAnswer, IdSource, LineVersion, PinnedNext, PinnedRole, PlannedBranch, PolicyRefusal, ReleasePlan,
    BranchState, ReleaseStore, StoreBranch, StoreResult, StoreWrite,
};

use super::{
    add_release_report, release_view_from, BranchView, CreatedView, ReleaseOutcome, ReleaseView, RoleView, StoreView,
};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const POLICY: &str = "1111111111111111111111111111111111111111";
const EARLIER: &str = "2222222222222222222222222222222222222222";
const GIT_LINE: &str = "fatal: the remote end hung up unexpectedly";
const NOTE: &str = "the policy at main (3333333333333333333333333333333333333333) differs from --policy-at \
                    1111111111111111111111111111111111111111: remotes now origin, mirror";
const PINNED: &str = "ccwuji add-release --version 1.3 --from develop=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa --from \
                      candidate=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb --policy-at \
                      1111111111111111111111111111111111111111 --actor bob";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn version() -> LineVersion {
    LineVersion { major: 1, minor: 3 }
}

fn plan() -> Option<ReleasePlan> {
    let planned = |role: &str, start: &str| PlannedBranch {
        role: role.to_string(),
        branch: format!("{role}-1.3.x"),
        start: oid(start),
    };
    Some(ReleasePlan {
        version: version(),
        branches: vec![planned("develop", A), planned("candidate", B)],
        policy_commit: oid(POLICY),
        remotes: vec!["origin".to_string()],
    })
}

fn copy(store: ReleaseStore, role: &str, state: land::BranchState, found: Option<&str>) -> StoreBranch {
    StoreBranch { store, role: role.to_string(), branch: format!("{role}-1.3.x"), state, found: found.map(oid) }
}

fn pin(role: &str, id: &str, source: IdSource) -> PinnedRole {
    PinnedRole { role: role.to_string(), id: oid(id), source }
}

fn origin() -> ReleaseStore {
    ReleaseStore::Remote("origin".to_string())
}

fn answer(outcome: land::ReleaseOutcome) -> AddReleaseAnswer {
    AddReleaseAnswer {
        op_id: "op-1".to_string(),
        plan: None,
        branches: Vec::new(),
        stores: Vec::new(),
        outcome,
        next: None,
        notes: Vec::new(),
        line_whole_at_read: true,
    }
}

fn view(outcome: ReleaseOutcome) -> ReleaseView {
    ReleaseView {
        actor: "bob".to_string(),
        outcome,
        version: None,
        policy_commit: None,
        roles: Vec::new(),
        stores: Vec::new(),
        created: Vec::new(),
        line_whole_at_read: true,
        guarded_on: Vec::new(),
        reason: None,
        said: Vec::new(),
        other_pushes: Vec::new(),
        next: None,
        policy_note: None,
    }
}

fn planned(outcome: ReleaseOutcome) -> ReleaseView {
    ReleaseView {
        version: Some("1.3".to_string()),
        policy_commit: Some(POLICY.to_string()),
        roles: vec![
            RoleView { role: "develop".to_string(), name: "develop-1.3.x".to_string(), start: A.to_string() },
            RoleView { role: "candidate".to_string(), name: "candidate-1.3.x".to_string(), start: B.to_string() },
        ],
        next: Some(PINNED.to_string()),
        ..view(outcome)
    }
}

fn store(store: &str, result: ReleaseOutcome, branches: [(&str, BranchState, Option<&str>); 2]) -> StoreView {
    StoreView {
        store: store.to_string(),
        reachable: true,
        result: Some(result),
        branches: branches
            .into_iter()
            .map(|(name, state, id)| BranchView { name: name.to_string(), state, id: id.map(str::to_string) })
            .collect(),
    }
}

fn created(store: &str, name: &str, id: &str) -> CreatedView {
    CreatedView { store: store.to_string(), name: name.to_string(), id: id.to_string() }
}

fn texts(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| line.to_string()).collect()
}

fn rows() -> Vec<(&'static str, AddReleaseAnswer, ReleaseView)> {
    vec![
        (
            "opened on local and origin: what was created, origin guarded, the note, the plan's pinned form",
            AddReleaseAnswer {
                plan: plan(),
                branches: vec![
                    copy(ReleaseStore::Local, "develop", land::BranchState::Created, Some(A)),
                    copy(ReleaseStore::Local, "candidate", land::BranchState::Stale, Some(C)),
                    copy(origin(), "develop", land::BranchState::Present, Some(A)),
                    copy(origin(), "candidate", land::BranchState::Created, Some(B)),
                ],
                stores: vec![
                    StoreResult { store: ReleaseStore::Local, write: StoreWrite::Written, guarded: vec![] },
                    StoreResult { store: origin(), write: StoreWrite::Written, guarded: texts(&["refs/heads/develop-1.3.x"]) },
                ],
                notes: texts(&[NOTE]),
                line_whole_at_read: false,
                ..answer(land::ReleaseOutcome::Opened)
            },
            ReleaseView {
                stores: vec![
                    store(
                        "local",
                        ReleaseOutcome::Opened,
                        [
                            ("develop-1.3.x", BranchState::Created, Some(A)),
                            ("candidate-1.3.x", BranchState::Stale, Some(C)),
                        ],
                    ),
                    store(
                        "origin",
                        ReleaseOutcome::Opened,
                        [
                            ("develop-1.3.x", BranchState::Present, Some(A)),
                            ("candidate-1.3.x", BranchState::Created, Some(B)),
                        ],
                    ),
                ],
                created: vec![created("local", "develop-1.3.x", A), created("origin", "candidate-1.3.x", B)],
                line_whole_at_read: false,
                guarded_on: texts(&["origin"]),
                policy_note: Some(NOTE.to_string()),
                ..planned(ReleaseOutcome::Opened)
            },
        ),
        (
            "pin conflict: the pin line, then land's words for where each id came from, land's pinned next",
            AddReleaseAnswer {
                plan: plan(),
                next: Some(PinnedNext {
                    version: version(),
                    from: vec![
                        pin("develop", A, IdSource::UnfinishedPlan { at: 7 }),
                        pin("candidate", C, IdSource::NewInRun),
                    ],
                    policy_at: oid(EARLIER),
                }),
                ..answer(land::ReleaseOutcome::PinConflict {
                    branch: "candidate-1.3.x".to_string(),
                    pinned: oid(B),
                    found: oid(C),
                })
            },
            ReleaseView {
                said: texts(&[
                    "candidate-1.3.x on the line record is at cccccccccccccccccccccccccccccccccccccccc, which does \
                     not contain the pinned bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                    "develop keeps aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa from the unfinished plan of 7",
                    "candidate starts at cccccccccccccccccccccccccccccccccccccccc, new in this run: no earlier id was \
                     found",
                ]),
                next: Some(
                    "ccwuji add-release --version 1.3 --from develop=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa --from \
                     candidate=cccccccccccccccccccccccccccccccccccccccc --policy-at \
                     2222222222222222222222222222222222222222 --actor bob"
                        .to_string(),
                ),
                ..planned(ReleaseOutcome::PinConflict)
            },
        ),
        (
            "push failed: git's line is the reason, said once without it",
            AddReleaseAnswer {
                plan: plan(),
                branches: vec![
                    copy(origin(), "develop", land::BranchState::Absent, None),
                    copy(origin(), "candidate", land::BranchState::Absent, None),
                ],
                stores: vec![StoreResult { store: origin(), write: StoreWrite::Failed { git_line: GIT_LINE.to_string() }, guarded: vec![] }],
                ..answer(land::ReleaseOutcome::PushFailed {
                    remote: "origin".to_string(),
                    git_line: GIT_LINE.to_string(),
                })
            },
            ReleaseView {
                stores: vec![store(
                    "origin",
                    ReleaseOutcome::PushFailed,
                    [("develop-1.3.x", BranchState::Absent, None), ("candidate-1.3.x", BranchState::Absent, None)],
                )],
                reason: Some("fatal: the remote end hung up unexpectedly".to_string()),
                said: texts(&["the push to origin failed; what origin holds now is listed above"]),
                ..planned(ReleaseOutcome::PushFailed)
            },
        ),
        (
            "dry run: an absent branch would be created at its plan start; an unknown one is kept as read",
            AddReleaseAnswer {
                plan: plan(),
                branches: vec![
                    copy(origin(), "develop", land::BranchState::Absent, None),
                    copy(origin(), "candidate", land::BranchState::Unknown, Some(C)),
                ],
                stores: vec![StoreResult { store: origin(), write: StoreWrite::NothingToWrite, guarded: vec![] }],
                ..answer(land::ReleaseOutcome::DryRun)
            },
            ReleaseView {
                stores: vec![store(
                    "origin",
                    ReleaseOutcome::AlreadyOpen,
                    [("develop-1.3.x", BranchState::Absent, None), ("candidate-1.3.x", BranchState::Unknown, Some(C))],
                )],
                created: vec![created("origin", "develop-1.3.x", A)],
                ..planned(ReleaseOutcome::DryRun)
            },
        ),
        (
            "no policy, no plan: the policy line and the sample as next",
            answer(land::ReleaseOutcome::Policy(PolicyRefusal::NoPolicy {
                branch: "main".to_string(),
                commit: oid(POLICY),
            })),
            ReleaseView {
                said: texts(&[
                    "this repository has no .wuji/release.toml at main (1111111111111111111111111111111111111111), so \
                     add-release has no line names or remotes; nothing ran",
                ]),
                next: Some(
                    "ccwuji add-release --sample develop-candidate > .wuji/release.toml, edit it, commit it to main, \
                     then repeat"
                        .to_string(),
                ),
                ..view(ReleaseOutcome::NoReleasePolicy)
            },
        ),
        (
            "bad policy: the key and rule, next naming the key",
            answer(land::ReleaseOutcome::Policy(PolicyRefusal::BadPolicy {
                key: "line.base".to_string(),
                rule: "line.base is a branch name".to_string(),
            })),
            ReleaseView {
                said: texts(&[".wuji/release.toml breaks a rule at line.base: line.base is a branch name"]),
                next: Some("fix line.base in .wuji/release.toml, commit it, then repeat".to_string()),
                ..view(ReleaseOutcome::BadReleasePolicy)
            },
        ),
        (
            "no tag for version: next names the version, a revision to give and the actor",
            answer(land::ReleaseOutcome::NoTagForVersion { version: LineVersion { major: 3, minor: 2 } }),
            ReleaseView {
                said: texts(&["no v3.2.* tag and no branch of the 3.2 line in any store"]),
                next: Some("ccwuji add-release --version 3.2 --from <rev> --actor bob".to_string()),
                ..view(ReleaseOutcome::NoTagForVersion)
            },
        ),
        (
            "unknown revision: refused, next asks for a commit this repository holds",
            answer(land::ReleaseOutcome::UnknownRevision { rev: "nosuch".to_string() }),
            ReleaseView {
                said: texts(&["\"nosuch\" names no commit in this repository; nothing was read or written"]),
                next: Some("name a commit this repository holds, then repeat".to_string()),
                ..view(ReleaseOutcome::Refused)
            },
        ),
    ]
}

#[test]
fn release_view_from_carries_the_answer() {
    for (case, answer, expected) in rows() {
        assert_eq!(release_view_from(&answer, "bob", "main", &[]), expected, "{case}");
    }
    for (case, outcome, writes, reachable, exit, word) in [
        (
            "unreachable backup only",
            land::ReleaseOutcome::RemoteUnreachable { remote: "backup".into() },
            vec![StoreWrite::Written, StoreWrite::Failed { git_line: "fatal: x".into() }],
            [true, false], verbs::report::ExitCode::Failure, "remote-unreachable",
        ),
        (
            "not reached does not mean unreachable",
            land::ReleaseOutcome::UnknownRole { role: "missing".into() },
            vec![StoreWrite::NotReached, StoreWrite::NotReached],
            [true, true], verbs::report::ExitCode::Usage, "usage",
        ),
        (
            "non-top failed store wins",
            land::ReleaseOutcome::Opened,
            vec![StoreWrite::Written, StoreWrite::Failed { git_line: "fatal: x".into() }],
            [true, true], verbs::report::ExitCode::Failure, "push-failed",
        ),
    ] {
        let stores = ["origin", "backup"].into_iter().zip(writes).map(|(name, write)| StoreResult {
            store: ReleaseStore::Remote(name.into()), write, guarded: vec![],
        }).collect();
        let answer = AddReleaseAnswer { plan: plan(), stores, ..answer(outcome) };
        let view = release_view_from(&answer, "bob", "main", &[]);
        assert_eq!(view.stores.iter().map(|store| store.reachable).collect::<Vec<_>>(), reachable, "{case}");
        let report = add_release_report(&view);
        let json: serde_json::Value = serde_json::from_str(&crate::report::render_json(&report)).unwrap();
        assert_eq!(json["stores"][0]["reachable"], reachable[0], "{case}");
        assert_eq!(json["stores"][1]["reachable"], reachable[1], "{case}");
        assert_eq!(report.exit, exit, "{case}");
        assert_eq!(report.outcome, word, "{case}");
        if case == "unreachable backup only" {
            assert_eq!(view.stores[1].result, Some(ReleaseOutcome::PushFailed));
            assert_eq!(report.lines, [
                "version 1.3",
                "develop develop-1.3.x starts at aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "candidate candidate-1.3.x starts at bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                "policy commit 1111111111111111111111111111111111111111",
                "origin: ",
                "backup: could not be read",
                "the push to backup failed and backup could not be read after it; what backup holds is unknown",
                "fatal: x",
            ]);
            assert!(json["reason"].is_null());
        }
    }
    for (case, write, result, exit, outcome) in [
        ("written", StoreWrite::Written, Some(ReleaseOutcome::Opened), verbs::report::ExitCode::Done, "opened"),
        ("nothing to write", StoreWrite::NothingToWrite, Some(ReleaseOutcome::AlreadyOpen), verbs::report::ExitCode::Done, "opened"),
        ("not reached", StoreWrite::NotReached, None, verbs::report::ExitCode::Done, "opened"),
        ("stale", StoreWrite::Stale { refname: "refs/heads/a".into() }, Some(ReleaseOutcome::KeptChanging), verbs::report::ExitCode::Refused, "kept-changing"),
        ("refused", StoreWrite::Refused { refname: "refs/heads/a".into(), reason: "hook".into() }, Some(ReleaseOutcome::PushRefused), verbs::report::ExitCode::Refused, "push-refused"),
        ("failed", StoreWrite::Failed { git_line: "fatal: x".into() }, Some(ReleaseOutcome::PushFailed), verbs::report::ExitCode::Failure, "push-failed"),
    ] {
        let answer = AddReleaseAnswer {
            plan: plan(),
            branches: vec![copy(origin(), "develop", BranchState::Absent, None)],
            stores: vec![StoreResult { store: origin(), write, guarded: vec![] }],
            ..answer(land::ReleaseOutcome::Opened)
        };
        let view = release_view_from(&answer, "bob", "main", &[]);
        assert_eq!(view.stores[0].result, result, "{case}");
        let report = add_release_report(&view);
        assert_eq!((report.exit, report.outcome.as_str()), (exit, outcome), "{case}");
        if case == "not reached" {
            assert_eq!(report.lines.last().unwrap(), "origin: not reached; develop-1.3.x absent");
        }
    }
    for (case, outcome, stores, expected) in [
        (
            "each failed remote appears once",
            land::ReleaseOutcome::PushFailed { remote: "origin".into(), git_line: "fatal: origin".into() },
            vec![
                StoreResult { store: origin(), write: StoreWrite::Failed { git_line: "fatal: origin".into() }, guarded: vec![] },
                StoreResult { store: ReleaseStore::Remote("backup".into()), write: StoreWrite::Failed { git_line: "fatal: backup".into() }, guarded: vec![] },
            ],
            vec!["the push to origin failed; what origin holds now is listed above", "fatal: origin", "the push to backup failed; what backup holds now is listed above", "fatal: backup"],
        ),
        (
            "each refused remote appears once",
            land::ReleaseOutcome::PushRefused { remote: "origin".into(), refname: "refs/heads/a".into(), reason: "hook a".into() },
            vec![
                StoreResult { store: origin(), write: StoreWrite::Refused { refname: "refs/heads/a".into(), reason: "hook a".into() }, guarded: vec![] },
                StoreResult { store: ReleaseStore::Remote("backup".into()), write: StoreWrite::Refused { refname: "refs/heads/b".into(), reason: "hook b".into() }, guarded: vec![] },
            ],
            vec!["origin refused refs/heads/a", "hook a", "backup refused refs/heads/b", "hook b"],
        ),
    ] {
        let answer = AddReleaseAnswer { stores, ..answer(outcome) };
        let report = add_release_report(&release_view_from(&answer, "bob", "main", &[]));
        for line in expected {
            assert_eq!(report.lines.iter().filter(|actual| actual.as_str() == line).count(), 1, "{case}: {line}");
        }
    }
    for whole in [false, true] {
        let stores = vec![
            StoreResult { store: origin(), write: StoreWrite::Written, guarded: texts(&["refs/heads/a"]) },
            StoreResult { store: ReleaseStore::Remote("backup".into()), write: StoreWrite::Written, guarded: texts(&["refs/heads/b"]) },
            StoreResult { store: ReleaseStore::Remote("empty".into()), write: StoreWrite::Written, guarded: vec![] },
        ];
        let answer = AddReleaseAnswer { stores, line_whole_at_read: whole, ..answer(land::ReleaseOutcome::Opened) };
        let report = add_release_report(&release_view_from(&answer, "bob", "main", &[]));
        let warnings = report.lines.iter().filter(|line| line.starts_with("a guarded branch on ")).map(String::as_str).collect::<Vec<_>>();
        let expected = if whole { vec![] } else { vec![
            "a guarded branch on origin may have changed after the push began: read the line with ccwuji releases before treating it as whole",
            "a guarded branch on backup may have changed after the push began: read the line with ccwuji releases before treating it as whole",
        ] };
        assert_eq!(warnings, expected, "line_whole_at_read={whole}");
    }
    let dry = AddReleaseAnswer {
        plan: plan(),
        branches: vec![copy(origin(), "candidate", BranchState::Unknown, Some(C))],
        stores: vec![StoreResult { store: origin(), write: StoreWrite::NotReached, guarded: vec![] }],
        ..answer(land::ReleaseOutcome::DryRun)
    };
    let report = add_release_report(&release_view_from(&dry, "bob", "main", &[]));
    assert!(report.lines.iter().any(|line| line.contains(
        "candidate-1.3.x present at cccccccccccccccccccccccccccccccccccccccc; whether it holds bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb is unknown until origin is fetched"
    )));
    let json: serde_json::Value = serde_json::from_str(&crate::report::render_json(&report)).unwrap();
    assert_eq!(json["stores"][0]["branches"][0]["state"], "unknown");
    let unreachable = answer(land::ReleaseOutcome::RemoteUnreachable { remote: "origin".into() });
    let given = texts(&["--feature", "--json"]);
    let retry = add_release_report(&release_view_from(&unreachable, "bob", "main", &given));
    assert_eq!(retry.next, "ccwuji add-release --feature --json --actor bob");
    for (case, outcome, expected_exit, expected_outcome, expected_next) in [
        ("opened next", land::ReleaseOutcome::Opened, verbs::report::ExitCode::Done, "opened", "ccwuji releases --actor bob"),
        ("already open next", land::ReleaseOutcome::AlreadyOpen, verbs::report::ExitCode::Done, "already-open", "ccwuji releases --actor bob"),
        ("no version next", land::ReleaseOutcome::NoVersion { looked_for: "a tag".into(), base: "develop".into(), base_id: oid(A) }, verbs::report::ExitCode::Usage, "no-version", "ccwuji add-release --version <X.Y> --from <rev> --actor bob"),
        ("missing origin next", land::ReleaseOutcome::RefMissing { refname: "refs/heads/main".into() }, verbs::report::ExitCode::Refused, "refused", "create refs/heads/main or give --policy-at <commit>, then repeat"),
        ("missing base next", land::ReleaseOutcome::RefMissing { refname: "refs/heads/develop".into() }, verbs::report::ExitCode::Refused, "refused", "create refs/heads/develop, or use --version <X.Y> --from <rev>, then repeat"),
        ("unreachable without a plan", land::ReleaseOutcome::RemoteUnreachable { remote: "origin".into() }, verbs::report::ExitCode::Failure, "remote-unreachable", "ccwuji add-release --feature --actor bob"),
    ] {
        let view = release_view_from(&answer(outcome), "bob", "main", &["--feature".into()]);
        let report = add_release_report(&view);
        assert_eq!(report.exit, expected_exit, "{case}");
        assert_eq!(report.outcome, expected_outcome, "{case}");
        assert_eq!(report.next, expected_next, "{case}");
        if case == "unreachable without a plan" {
            assert!(view.version.is_none() && view.roles.is_empty() && view.policy_commit.is_none(), "{case}");
        }
    }
}
