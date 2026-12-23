// codechi:test zut

use wuji_types::Oid;

use super::remove_key::remove_key;

#[test]
fn remove_key_names_the_branch_and_full_tip() {
    for (branch, tip, expected) in [
        (
            "refs/heads/req/a/b",
            "0123456789abcdef0123456789abcdef01234567",
            "folders:remove:refs/heads/req/a/b@0123456789abcdef0123456789abcdef01234567",
        ),
        (
            "refs/heads/req/zone/task",
            "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789",
            "folders:remove:refs/heads/req/zone/task@abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789",
        ),
    ] {
        assert_eq!(remove_key(branch, &Oid::parse(tip).unwrap()), expected, "{branch}");
    }
}
