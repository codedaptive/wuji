// codechi:test zut
use std::time::Duration;

use super::FOLDERS_WAIT_DEFAULT;

/// SPEC-oplog WO-oplog-3: WUJI_FOLDERS_WAIT_SECS unset is 120 seconds.
#[test]
fn folders_wait_default_is_the_specs_120_seconds() {
    assert_eq!(FOLDERS_WAIT_DEFAULT, Duration::from_secs(120));
}
