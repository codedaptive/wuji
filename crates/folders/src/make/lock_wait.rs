use std::time::Duration;

use wuji_types::{LockName, LockRecord};

#[derive(Clone, Copy)]
pub struct LockWait<'a> {
    pub bound: Duration,
    pub notify: &'a dyn Fn(&LockName, &LockRecord),
}
