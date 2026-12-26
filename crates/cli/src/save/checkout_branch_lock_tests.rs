// codechi:test zut
use wuji_types::{CheckoutRecord, LockName, Oid};

use super::checkout_branch_lock;

#[test]
fn a_checkout_locks_its_own_short_branch_name() {
    for (branch, key) in [("refs/heads/work-a", "work-a"), ("refs/heads/feature/x", "feature_x")] {
        let record = CheckoutRecord {
            branch: branch.to_string(),
            parent: "refs/heads/main".to_string(),
            base: Oid::parse(&"a".repeat(40)).unwrap(),
            paths: vec!["src".to_string()],
            actor: "ops".to_string(),
        };
        assert_eq!(checkout_branch_lock(&record), LockName::Join(key.to_string()), "{branch}");
    }
}
