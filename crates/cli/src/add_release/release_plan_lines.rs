use land::BranchState;

use super::{BranchView, ReleaseOutcome, ReleaseView, RoleView, StoreView};

pub(crate) fn release_plan_lines(view: &ReleaseView) -> Vec<String> {
    if view.version.is_none() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    lines.extend(view.version.iter().map(|version| format!("version {version}")));
    lines.extend(view.roles.iter().map(|role| format!("{} {} starts at {}", role.role, role.name, role.start)));
    lines.extend(view.policy_commit.iter().map(|commit| format!("policy commit {commit}")));
    lines.extend(view.stores.iter().map(|store| store_line(store, &view.roles)));
    let made = if view.outcome == ReleaseOutcome::DryRun { "would create" } else { "created" };
    lines.extend(
        view.created.iter().map(|created| format!("{made} {} at {} on {}", created.name, created.id, created.store)),
    );
    lines
}

fn store_line(store: &StoreView, roles: &[RoleView]) -> String {
    if !store.reachable {
        return format!("{}: could not be read", store.store);
    }
    let branches = store.branches.iter().map(|branch| branch_text(branch, &store.store, roles)).collect::<Vec<_>>();
    let status = if store.result.is_none() { "not reached; " } else { "" };
    format!("{}: {status}{}", store.store, branches.join(", "))
}

fn branch_text(branch: &BranchView, store: &str, roles: &[RoleView]) -> String {
    let name = &branch.name;
    let id = branch.id.as_deref().unwrap_or("-");
    match branch.state {
        BranchState::Absent => format!("{name} absent"),
        BranchState::Created => format!("{name} created at {id}"),
        BranchState::Present => format!("{name} present at {id}"),
        BranchState::Stale => format!("{name} stale at {id}"),
        BranchState::Divergent => format!("{name} divergent at {id}"),
        BranchState::Unknown => {
            let start = roles.iter().find(|role| role.name == *name).map_or("-", |role| role.start.as_str());
            format!("{name} present at {id}; whether it holds {start} is unknown until {store} is fetched")
        }
    }
}
