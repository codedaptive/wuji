use git_memory::GitMemory;
use oplog_memory::LogMemory;
use snapshot::SnapshotTarget;
use std::{path::PathBuf, sync::Arc};
use system_memory::Memory;
use wuji_types::Oid;

pub struct Fixture {
    pub top: PathBuf,
    pub files: Arc<Memory>,
    pub git: &'static GitMemory,
    pub log: LogMemory<'static, GitMemory>,
    pub head: Oid,
    pub target: SnapshotTarget,
    pub refname: String,
}
