// codechi:test zut
use std::path::Path;

use wuji_types::{CheckoutRecord, Oid};

use super::checkout_line;

#[test]
fn a_checkout_is_named_with_its_parent_and_branch() {
    let record = CheckoutRecord {
        branch: "refs/heads/fix/a".to_string(),
        parent: "refs/heads/topic".to_string(),
        base: Oid::parse(&"a".repeat(40)).expect("a valid oid"),
        paths: vec!["src".to_string()],
        actor: "ann".to_string(),
    };
    assert_eq!(checkout_line(Path::new("/w/a"), &record), "/w/a is a checkout of topic on fix/a");
}
