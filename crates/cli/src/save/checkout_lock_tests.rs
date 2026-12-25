// codechi:test zut
use verbs::report::ExitCode;
use wuji_types::{CheckoutRecord, LockName, Oid};

use super::checkout_lock;

fn from(parent: &str) -> CheckoutRecord {
    CheckoutRecord {
        branch: "refs/heads/work-a".to_string(),
        parent: parent.to_string(),
        base: Oid::parse(&"a".repeat(40)).unwrap(),
        paths: vec!["src".to_string()],
        actor: "ops".to_string(),
    }
}

#[test]
fn a_checkout_locks_its_parents_short_name() {
    assert_eq!(checkout_lock("save", &from("refs/heads/main")), Ok(LockName::Join("main".to_string())));
}

#[test]
fn a_checkout_whose_parent_cannot_name_a_lock_is_refused_naming_the_parent() {
    let refused = checkout_lock("need", &from("refs/heads/topic/a")).unwrap_err();
    assert_eq!((refused.verb.as_str(), refused.exit), ("need", ExitCode::Refused));
    assert_eq!(refused.lines, ["the parent branch \"topic/a\" cannot name a lock file; nothing ran"]);
}
