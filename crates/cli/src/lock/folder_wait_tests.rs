use std::time::Duration;

use super::folder_wait;

#[test]
fn folder_wait_preserves_the_bound() {
    assert_eq!(folder_wait(Duration::from_secs(7)).bound, Duration::from_secs(7));
}
