// codechi:test zut
use wuji_types::{CheckoutRecord, LockName, Oid};

use super::checkout_lock;

#[test]
fn a_checkout_locks_its_parents_short_name() {
    for (parent, key) in [("refs/heads/main", "main"), ("refs/heads/topic/a", "topic_a")] {
        let record = CheckoutRecord {
            branch: "refs/heads/work-a".to_string(),
            parent: parent.to_string(),
            base: Oid::parse(&"a".repeat(40)).unwrap(),
            paths: vec!["src".to_string()],
            actor: "ops".to_string(),
        };
        assert_eq!(checkout_lock(&record), LockName::Join(key.to_string()), "{parent}");
    }
}
