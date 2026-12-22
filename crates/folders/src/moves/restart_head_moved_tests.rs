// codechi:test zut

use super::restart_head_moved::restart_head_moved;
use crate::test_ref_pairs::oid;

#[test]
fn restart_head_moved_checks_branch_and_tip() {
    let branch = Some("refs/heads/zone/core".into());
    let other = Some("refs/heads/zone/other".into());
    let tip = Some(oid(&"a".repeat(40)));
    let next = Some(oid(&"b".repeat(40)));
    for (listed, current, expected) in [
        ((&branch, &tip), (&branch, &tip), false),
        ((&branch, &tip), (&branch, &next), true),
        ((&branch, &tip), (&other, &tip), true),
        ((&None, &tip), (&branch, &tip), true),
        ((&branch, &None), (&branch, &None), false),
        ((&None, &None), (&None, &None), false),
    ] {
        assert_eq!(restart_head_moved(listed, current), expected, "{listed:?} -> {current:?}");
    }
}
