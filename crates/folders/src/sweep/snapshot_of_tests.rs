// codechi:test zit
//! Non-request branches do not have snapshot refs, even when similar names exist.

use super::snapshot_of;
use crate::test_ref_pairs::refs;

#[test]
fn a_non_request_branch_has_no_snapshot_ref() {
    let input = refs(&[
        ("0123456789abcdef0123456789abcdef01234567", "refs/wuji/snap/z/r"),
        ("fedcba9876543210fedcba9876543210fedcba98", "refs/wuji/snap/zone/z"),
        ("1111111111111111111111111111111111111111", "refs/wuji/snap/main"),
    ]);
    for branch in ["refs/heads/zone/z/r", "refs/heads/zone/z", "refs/heads/main"] {
        assert_eq!(snapshot_of(branch, &input), None, "branch={branch}");
    }
}
