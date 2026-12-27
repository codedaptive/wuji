use land::{FoundBranch, ReleasesAnswer};

use super::{LineRoleView, LineView, ReleasesView, StoreIdView};
use crate::add_release::{line_version_text, store_name};

pub(crate) fn releases_view_from(answer: &ReleasesAnswer) -> ReleasesView {
    ReleasesView {
        policy_commit: answer.policy_commit.to_string(),
        lines: answer
            .lines
            .iter()
            .map(|line| LineView {
                version: line_version_text(&line.version),
                whole: line.whole,
                roles: line.branches.iter().map(role_view).collect(),
            })
            .collect(),
    }
}

fn role_view(branch: &FoundBranch) -> LineRoleView {
    LineRoleView {
        role: branch.role.clone(),
        name: branch.branch.clone(),
        stores: branch
            .stores
            .iter()
            .map(|copy| StoreIdView { store: store_name(&copy.store), id: copy.id.as_ref().map(ToString::to_string) })
            .collect(),
    }
}
