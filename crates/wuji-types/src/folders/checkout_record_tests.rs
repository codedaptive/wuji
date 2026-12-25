// codechi:test zut
use crate::Oid;

use super::CheckoutRecord;

fn record() -> CheckoutRecord {
    CheckoutRecord {
        branch: "refs/heads/fix-a".to_string(),
        parent: "refs/heads/main".to_string(),
        base: Oid::parse("489d82745705a031306253da29bdad7aee19d2e5").unwrap(),
        paths: vec!["crates/a".to_string(), "docs".to_string()],
        actor: "fix-a".to_string(),
    }
}

#[test]
fn checkout_record_holds_branch_parent_base_paths_and_actor() {
    let copy = record().clone();
    assert_eq!(copy.branch, "refs/heads/fix-a");
    assert_eq!(copy.parent, "refs/heads/main");
    assert_eq!(copy.base.as_str(), "489d82745705a031306253da29bdad7aee19d2e5");
    assert_eq!(copy.paths, ["crates/a", "docs"]);
    assert_eq!(copy.actor, "fix-a");
}

#[test]
fn checkout_record_is_equal_only_when_every_field_is() {
    assert_eq!(record(), record());
    let rows = [
        (
            "branch",
            CheckoutRecord {
                branch: "refs/heads/fix-b".to_string(),
                ..record()
            },
        ),
        (
            "parent",
            CheckoutRecord {
                parent: "refs/heads/topic".to_string(),
                ..record()
            },
        ),
        (
            "base",
            CheckoutRecord {
                base: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
                ..record()
            },
        ),
        (
            "paths",
            CheckoutRecord {
                paths: vec!["crates/a".to_string()],
                ..record()
            },
        ),
        (
            "actor",
            CheckoutRecord {
                actor: "fix-b".to_string(),
                ..record()
            },
        ),
    ];
    for (name, other) in rows {
        assert_ne!(other, record(), "{name}");
    }
}
