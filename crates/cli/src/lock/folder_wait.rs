use std::time::Duration;

use wuji_types::LockWait;

use super::wait_notice;

pub(crate) fn folder_wait(bound: Duration) -> LockWait<'static> {
    LockWait { bound, notify: &wait_notice }
}
