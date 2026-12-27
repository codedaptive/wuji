use land::BranchState;

use super::{BranchView, CreatedView, ReleaseOutcome, ReleaseView, RoleView, StoreView};

pub(crate) fn release_view_fixture() -> ReleaseView {
    ReleaseView {
        actor: "bob".to_string(),
        outcome: ReleaseOutcome::Opened,
        version: Some("1.3".to_string()),
        policy_commit: Some("p0p0".to_string()),
        roles: vec![role("develop", "a1a1"), role("candidate", "b2b2")],
        stores: vec![
            StoreView {
                store: "local".to_string(),
                reachable: true,
                result: Some(ReleaseOutcome::Opened),
                branches: vec![
                    branch("develop-1.3.x", BranchState::Created, Some("a1a1")),
                    branch("candidate-1.3.x", BranchState::Stale, Some("c3c3")),
                ],
            },
            StoreView {
                store: "origin".to_string(),
                reachable: true,
                result: Some(ReleaseOutcome::AlreadyOpen),
                branches: vec![
                    branch("develop-1.3.x", BranchState::Present, Some("a1a1")),
                    branch("candidate-1.3.x", BranchState::Absent, None),
                ],
            },
        ],
        created: vec![CreatedView {
            store: "local".to_string(),
            name: "develop-1.3.x".to_string(),
            id: "a1a1".to_string(),
        }],
        line_whole_at_read: true,
        guarded_on: Vec::new(),
        reason: None,
        said: Vec::new(),
        other_pushes: Vec::new(),
        next: None,
        policy_note: None,
    }
}

fn role(role: &str, start: &str) -> RoleView {
    RoleView { role: role.to_string(), name: format!("{role}-1.3.x"), start: start.to_string() }
}

fn branch(name: &str, state: BranchState, id: Option<&str>) -> BranchView {
    BranchView { name: name.to_string(), state, id: id.map(str::to_string) }
}
