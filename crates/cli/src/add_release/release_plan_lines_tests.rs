// codechi:test zut

use super::release_view_fixture::release_view_fixture;
use super::{release_plan_lines, BranchView, ReleaseOutcome, ReleaseView, StoreView};
use land::BranchState;

fn dry_run() -> ReleaseView {
    let mut view = release_view_fixture();
    view.outcome = ReleaseOutcome::DryRun;
    view.stores = vec![
        StoreView {
            store: "local".to_string(),
            reachable: true,
            result: Some(ReleaseOutcome::DryRun),
            branches: vec![BranchView { name: "develop-1.3.x".to_string(), state: BranchState::Divergent, id: None }],
        },
        StoreView {
            store: "origin".to_string(),
            reachable: true,
            result: Some(ReleaseOutcome::DryRun),
            branches: vec![BranchView {
                name: "develop-1.3.x".to_string(),
                state: BranchState::Unknown,
                id: Some("d4d4".to_string()),
            }],
        },
        StoreView {
            store: "backup".to_string(),
            reachable: false,
            result: Some(ReleaseOutcome::RemoteUnreachable),
            branches: Vec::new(),
        },
    ];
    view
}

fn bare() -> ReleaseView {
    ReleaseView {
        version: None,
        policy_commit: None,
        roles: Vec::new(),
        stores: Vec::new(),
        created: Vec::new(),
        ..release_view_fixture()
    }
}

#[test]
fn release_plan_lines_give_the_plan_each_store_and_what_was_made() {
    let rows: Vec<(&str, ReleaseView, Vec<&str>)> = vec![
        (
            "opened",
            release_view_fixture(),
            vec![
                "version 1.3",
                "develop develop-1.3.x starts at a1a1",
                "candidate candidate-1.3.x starts at b2b2",
                "policy commit p0p0",
                "local: develop-1.3.x created at a1a1, candidate-1.3.x stale at c3c3",
                "origin: develop-1.3.x present at a1a1, candidate-1.3.x absent",
                "created develop-1.3.x at a1a1 on local",
            ],
        ),
        (
            "dry run",
            dry_run(),
            vec![
                "version 1.3",
                "develop develop-1.3.x starts at a1a1",
                "candidate candidate-1.3.x starts at b2b2",
                "policy commit p0p0",
                "local: develop-1.3.x divergent at -",
                "origin: develop-1.3.x present at d4d4; whether it holds a1a1 is unknown until origin is fetched",
                "backup: could not be read",
                "would create develop-1.3.x at a1a1 on local",
            ],
        ),
        ("nothing known", bare(), vec![]),
    ];
    for (name, view, expected) in rows {
        assert_eq!(release_plan_lines(&view), expected, "{name}");
    }
}
