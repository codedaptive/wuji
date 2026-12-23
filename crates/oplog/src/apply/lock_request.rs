use std::path::Path;
use std::time::Duration;

use wuji_types::LockName;
use crate::locks::PidProbe;

#[derive(Clone, Copy)]
pub struct LockRequest<'a> {
    pub common: &'a Path,
    pub name: &'a LockName,
    pub key: &'a str,
    pub wait: Duration,
    pub pids: &'a dyn PidProbe,
}
