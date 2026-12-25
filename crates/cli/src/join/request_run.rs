//! What a request verb (join, resolve) reads once, before its lock.
//! A bare type; request_run_for makes it (save_run_for and run_folder_release make it too), and request_run_for_tests
//! exercises it.

use std::time::Duration;

use gitio::Git;
use snapshot::SnapshotTarget;
use wuji_types::LockName;

use crate::config::{Config, SnapshotSettings};
use crate::context::FolderContext;

/// `git` runs in the folder's top; `config` is the Wuji config the run reads (its receipts and save_refuse lists);
/// `request_ref` is the request branch's full ref name; `lock` the verb's lock and `key` its op key.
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
    pub key: String,
}
