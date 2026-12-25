// codechi:test zut
use wuji_types::{CheckoutRecord, Oid, SnapshotTarget};

use super::checkout_target;

#[test]
fn a_checkout_target_holds_the_full_branch_and_acts_as_its_short_name() {
    let record = CheckoutRecord {
        branch: "refs/heads/topic/a".to_string(),
        parent: "refs/heads/main".to_string(),
        base: Oid::parse(&"a".repeat(40)).unwrap(),
        paths: vec!["src".to_string()],
        actor: "ops".to_string(),
    };
    assert_eq!(
        checkout_target(&record),
        SnapshotTarget::Checkout { branch: "refs/heads/topic/a".to_string(), actor: "topic/a".to_string() }
    );
}
