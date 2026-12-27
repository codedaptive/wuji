// codechi:test zut

use super::release_view_fixture::release_view_fixture;
use super::{add_release_fields, BranchView, ReleaseOutcome, ReleaseView, StoreView};
use land::BranchState;
use verbs::report::OutValue;

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

fn object(members: &[(&str, OutValue)]) -> OutValue {
    OutValue::Object(members.iter().map(|(name, value)| (name.to_string(), value.clone())).collect())
}

fn branch(name: &str, state: &str, id: OutValue) -> OutValue {
    object(&[("name", text(name)), ("state", text(state)), ("id", id)])
}

fn fields(members: Vec<(&str, OutValue)>) -> Vec<(String, OutValue)> {
    members.into_iter().map(|(name, value)| (name.to_string(), value)).collect()
}

fn unknown_without_version() -> ReleaseView {
    ReleaseView {
        outcome: ReleaseOutcome::DryRun,
        version: None,
        policy_commit: None,
        roles: Vec::new(),
        stores: vec![StoreView {
            store: "origin".to_string(),
            reachable: false,
            result: Some(ReleaseOutcome::DryRun),
            branches: vec![
                BranchView { name: "d".to_string(), state: BranchState::Unknown, id: Some("e5e5".to_string()) },
                BranchView { name: "c".to_string(), state: BranchState::Divergent, id: None },
            ],
        }],
        created: Vec::new(),
        line_whole_at_read: false,
        ..release_view_fixture()
    }
}

#[test]
fn add_release_fields_give_the_json_shape() {
    let opened = ReleaseView { reason: Some("hook said no".to_string()), ..release_view_fixture() };
    let rows: Vec<(&str, ReleaseView, Vec<(String, OutValue)>)> = vec![
        (
            "opened",
            opened,
            fields(vec![
                ("version", text("1.3")),
                ("policy_commit", text("p0p0")),
                (
                    "roles",
                    OutValue::List(vec![
                        object(&[("role", text("develop")), ("name", text("develop-1.3.x")), ("start", text("a1a1"))]),
                        object(&[
                            ("role", text("candidate")),
                            ("name", text("candidate-1.3.x")),
                            ("start", text("b2b2")),
                        ]),
                    ]),
                ),
                (
                    "stores",
                    OutValue::List(vec![
                        object(&[
                            ("store", text("local")),
                            ("reachable", OutValue::Bool(true)),
                            (
                                "branches",
                                OutValue::List(vec![
                                    branch("develop-1.3.x", "created", text("a1a1")),
                                    branch("candidate-1.3.x", "stale", text("c3c3")),
                                ]),
                            ),
                        ]),
                        object(&[
                            ("store", text("origin")),
                            ("reachable", OutValue::Bool(true)),
                            (
                                "branches",
                                OutValue::List(vec![
                                    branch("develop-1.3.x", "present", text("a1a1")),
                                    branch("candidate-1.3.x", "absent", OutValue::Null),
                                ]),
                            ),
                        ]),
                    ]),
                ),
                (
                    "created",
                    OutValue::List(vec![object(&[
                        ("store", text("local")),
                        ("name", text("develop-1.3.x")),
                        ("id", text("a1a1")),
                    ])]),
                ),
                ("line_whole_at_read", OutValue::Bool(true)),
                ("reason", text("hook said no")),
            ]),
        ),
        (
            "nulls and unknown",
            unknown_without_version(),
            fields(vec![
                ("version", OutValue::Null),
                ("policy_commit", OutValue::Null),
                ("roles", OutValue::List(vec![])),
                (
                    "stores",
                    OutValue::List(vec![object(&[
                        ("store", text("origin")),
                        ("reachable", OutValue::Bool(false)),
                        (
                            "branches",
                            OutValue::List(vec![
                                branch("d", "unknown", text("e5e5")),
                                branch("c", "divergent", OutValue::Null),
                            ]),
                        ),
                    ])]),
                ),
                ("created", OutValue::List(vec![])),
                ("line_whole_at_read", OutValue::Bool(false)),
                ("reason", OutValue::Null),
            ]),
        ),
    ];
    for (name, view, expected) in rows {
        assert_eq!(add_release_fields(&view, view.reason.as_deref()), expected, "{name}");
    }
}
