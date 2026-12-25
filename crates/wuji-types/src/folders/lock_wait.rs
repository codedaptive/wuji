use std::time::Duration;

use crate::{LockName, LockRecord};

#[derive(Clone, Copy)]
pub struct LockWait<'a> {
    pub bound: Duration,
    pub notify: &'a dyn Fn(&LockName, &LockRecord),
}
