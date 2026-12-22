// codechi:test zut
// SPEC-oplog WO-oplog-3: with_lock waits 120 s for folders.
#[test]
fn with_lock_tests_default_folders_wait_is_120_seconds() {
    assert_eq!(super::with_lock::FOLDERS_WAIT_DEFAULT, std::time::Duration::from_secs(120));
}
