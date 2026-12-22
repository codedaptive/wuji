// codechi:test zut

#[test]
fn max_name_bytes_is_100_at_the_crate_root() {
    assert_eq!(crate::MAX_NAME_BYTES, 100);
}
