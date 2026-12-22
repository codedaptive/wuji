use std::path::Path;
use std::time::Duration;

use gitio::Git;

use crate::locks::{LockName, PidProbe};

#[derive(Clone, Copy)]
pub struct LockRequest<'a> {
    pub git: &'a Git,
    pub common: &'a Path,
    pub name: &'a LockName,
    pub key: &'a str,
    pub wait: Duration,
    pub pids: &'a dyn PidProbe,
}
