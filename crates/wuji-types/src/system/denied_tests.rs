// codechi:test zut
use super::DENIED;

#[test]
fn denied_is_the_permission_denied_text() {
    assert_eq!(DENIED, "Permission denied (os error 13)");
}
