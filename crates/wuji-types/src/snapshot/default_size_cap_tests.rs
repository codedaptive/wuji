// codechi:test zut
use crate::DEFAULT_SIZE_CAP;

#[test]
fn default_size_cap_is_5_242_880_bytes() {
    assert_eq!(DEFAULT_SIZE_CAP, 5_242_880);
}
