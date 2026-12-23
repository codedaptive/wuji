use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::{path::PathBuf, sync::Arc};
use system_memory::Memory;
use wuji_types::Oid;

pub struct Fixture {
    pub top: PathBuf,
    pub git: &'static GitMemory,
    pub log: LogMemory<'static, GitMemory>,
    pub files: Arc<Memory>,
    pub head: Oid,
    pub common: PathBuf,
}
