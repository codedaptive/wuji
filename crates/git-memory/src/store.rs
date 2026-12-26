use crate::{failure::Failure, folder_state::FolderState, object::Object, ref_move::RefMove, GitMemory};
use std::path::PathBuf;
use std::collections::BTreeMap;
use wuji_types::{HookedCommitRefusal, Oid, OperationLabel, Version};

#[derive(Debug)]
pub(crate) struct Store {
    pub version: Version,
    pub keep_emptied: bool,
    pub bare: bool,
    pub objects: BTreeMap<Oid, Object>,
    pub refs: BTreeMap<String, Oid>,
    pub folders: BTreeMap<PathBuf, FolderState>,
    pub remotes: BTreeMap<String, GitMemory>,
    pub failures: Vec<Failure>,
    pub ref_moves: Vec<RefMove>,
    pub labels: Vec<OperationLabel>,
    pub replay_unavailable: bool,
    pub unreadable_answer: Option<String>,
    pub commit_refusal: Option<HookedCommitRefusal>,
}
