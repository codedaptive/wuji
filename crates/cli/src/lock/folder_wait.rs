use std::time::Duration;

use super::wait_notice;

pub(crate) fn folder_wait(bound: Duration) -> folders::LockWait<'static> {
    folders::LockWait { bound, notify: &wait_notice }
}
