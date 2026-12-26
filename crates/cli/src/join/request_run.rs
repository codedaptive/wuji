use std::time::Duration;

use gitio::Git;
use wuji_types::{LockName, SnapshotTarget};

use verbs::config::{Config, SnapshotSettings};
use verbs::context::FolderContext;

#[derive(Debug, Clone)]
pub struct RequestRun<'a> {
    pub git: Git,
    pub folder: &'a FolderContext,
    pub folders_wait: Duration,
    pub config: &'a Config,
    pub settings: SnapshotSettings,
    pub target: SnapshotTarget,
    pub request_ref: String,
    pub lock: LockName,
    pub own_lock: Option<LockName>,
    pub key: String,
}
