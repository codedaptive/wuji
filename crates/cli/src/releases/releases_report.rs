use super::{LineRoleView, LineView, ReleasesView, StoreIdView, VERB};
use verbs::report::{ExitCode, OutValue, Report};

pub(crate) fn releases_report(view: &ReleasesView) -> Report {
    let mut lines = vec![format!("policy commit {}", view.policy_commit)];
    let next = if view.lines.is_empty() {
        lines.push("no release lines found".into());
        "ccwuji add-release --feature --actor <name>"
    } else {
        "nothing to do"
    };
    for line in &view.lines {
        lines.push(format!("{} {}", line.version, if line.whole { "whole" } else { "not whole" }));
        lines.extend(line.roles.iter().map(role_line));
    }
    Report {
        verb: VERB.into(),
        exit: ExitCode::Done,
        outcome: "listed".into(),
        lines,
        owner: None,
        next: next.into(),
        fields: vec![
            ("policy_commit".into(), OutValue::Text(view.policy_commit.clone())),
            ("lines".into(), OutValue::List(view.lines.iter().map(line_value).collect())),
        ],
    }
}

fn role_line(role: &LineRoleView) -> String {
    let stores: Vec<String> = role
        .stores
        .iter()
        .map(|store| format!("{} {}", store.store, store.id.as_deref().unwrap_or("absent")))
        .collect();
    format!("{} {}: {}", role.role, role.name, stores.join(", "))
}

fn line_value(line: &LineView) -> OutValue {
    OutValue::Object(vec![
        ("version".into(), OutValue::Text(line.version.clone())),
        ("whole".into(), OutValue::Bool(line.whole)),
        ("roles".into(), OutValue::List(line.roles.iter().map(role_value).collect())),
    ])
}

fn role_value(role: &LineRoleView) -> OutValue {
    OutValue::Object(vec![
        ("role".into(), OutValue::Text(role.role.clone())),
        ("name".into(), OutValue::Text(role.name.clone())),
        ("stores".into(), OutValue::List(role.stores.iter().map(store_value).collect())),
    ])
}

fn store_value(store: &StoreIdView) -> OutValue {
    OutValue::Object(vec![
        ("store".into(), OutValue::Text(store.store.clone())),
        ("id".into(), store.id.clone().map_or(OutValue::Null, OutValue::Text)),
    ])
}
