use std::time::Duration;

use super::FOLDERS_WAIT_DEFAULT;

/// SPEC-folders "The folders wait": the plain forms wait the default, 120 seconds.
#[test]
fn folders_wait_default_is_the_specs_120_seconds() {
    assert_eq!(FOLDERS_WAIT_DEFAULT, Duration::from_secs(120));
}
