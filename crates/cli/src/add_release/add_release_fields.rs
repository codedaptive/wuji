use land::BranchState;
use verbs::report::OutValue;

use super::{BranchView, ReleaseView, StoreView};

pub(crate) fn add_release_fields(view: &ReleaseView, reason: Option<&str>) -> Vec<(String, OutValue)> {
    let roles = view.roles.iter().map(|role| {
        object(vec![("role", text(&role.role)), ("name", text(&role.name)), ("start", text(&role.start))])
    });
    let created = view.created.iter().map(|created| {
        object(vec![("store", text(&created.store)), ("name", text(&created.name)), ("id", text(&created.id))])
    });
    vec![
        ("version".to_string(), text_or_null(view.version.as_deref())),
        ("policy_commit".to_string(), text_or_null(view.policy_commit.as_deref())),
        ("roles".to_string(), OutValue::List(roles.collect())),
        ("stores".to_string(), OutValue::List(view.stores.iter().map(store_value).collect())),
        ("created".to_string(), OutValue::List(created.collect())),
        ("line_whole_at_read".to_string(), OutValue::Bool(view.line_whole_at_read)),
        ("reason".to_string(), text_or_null(reason)),
    ]
}

fn store_value(store: &StoreView) -> OutValue {
    object(vec![
        ("store", text(&store.store)),
        ("reachable", OutValue::Bool(store.reachable)),
        ("branches", OutValue::List(store.branches.iter().map(branch_value).collect())),
    ])
}

fn branch_value(branch: &BranchView) -> OutValue {
    let state = match branch.state {
        BranchState::Absent => "absent",
        BranchState::Created => "created",
        BranchState::Present => "present",
        BranchState::Stale => "stale",
        BranchState::Divergent => "divergent",
        BranchState::Unknown => "unknown",
    };
    object(vec![("name", text(&branch.name)), ("state", text(state)), ("id", text_or_null(branch.id.as_deref()))])
}

fn object(members: Vec<(&str, OutValue)>) -> OutValue {
    OutValue::Object(members.into_iter().map(|(name, value)| (name.to_string(), value)).collect())
}

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

fn text_or_null(value: Option<&str>) -> OutValue {
    value.map_or(OutValue::Null, text)
}
