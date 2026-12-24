// codechi:test zut
use super::kept_ref;
use wuji_types::Oid;

#[test]
fn keeps_only_request_branches_under_the_full_remote_id() {
    let id = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    for (name, expected) in [
        ("refs/heads/req/z/r", Some("refs/wuji/checkpoints/z/r/0123456789abcdef0123456789abcdef01234567")),
        ("refs/heads/zone/z/r", None),
        ("refs/heads/req/z", None),
        ("refs/heads/req//r", None),
        ("refs/heads/req/z/", None),
        ("refs/heads/req/z/r/x", None),
    ] {
        assert_eq!(kept_ref(name, &id).as_deref(), expected, "{name}");
    }
}
