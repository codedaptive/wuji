use crate::{folder_state::FolderState, object::Object, GitMemory};
use std::path::PathBuf;
use std::collections::BTreeMap;
use wuji_types::{GitError, Oid, OperationLabel, Version};

#[derive(Debug)]
pub(crate) struct Store {
    pub version: Version,
    pub keep_emptied: bool,
    pub objects: BTreeMap<Oid, Object>,
    pub refs: BTreeMap<String, Oid>,
    pub folders: BTreeMap<PathBuf, FolderState>,
    pub remotes: BTreeMap<String, GitMemory>,
    pub failures: Vec<(String, GitError)>,
    pub labels: Vec<OperationLabel>,
}
