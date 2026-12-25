use crate::{
    CommitPathsCall, FolderSavedStateCall, SaveCall, SaveFromSnapshotCall, SavedPathsCall, SnapshotFolderCall,
    SnapshotFolderFormattedCall,
};
use std::cell::RefCell;
use std::collections::VecDeque;
use wuji_types::{
    CommitPathsFailure, CommitPathsOutcome, SaveError, SaveOutcome, SavedPath, SavedState, SavedWithSnapshot,
    SnapshotError, SnapshotOutcome,
};

#[derive(Default)]
pub struct SnapshotMemory {
    pub(crate) answers: RefCell<VecDeque<Result<CommitPathsOutcome, CommitPathsFailure>>>,
    pub(crate) calls: RefCell<Vec<CommitPathsCall>>,
    pub(crate) save_answers: RefCell<VecDeque<Result<SaveOutcome, SaveError>>>,
    pub(crate) save_calls: RefCell<Vec<SaveCall>>,
    pub(crate) save_from_snapshot_answers: RefCell<VecDeque<Result<SavedWithSnapshot, SaveError>>>,
    pub(crate) save_from_snapshot_calls: RefCell<Vec<SaveFromSnapshotCall>>,
    pub(crate) snapshot_folder_answers: RefCell<VecDeque<Result<SnapshotOutcome, SnapshotError>>>,
    pub(crate) snapshot_folder_calls: RefCell<Vec<SnapshotFolderCall>>,
    pub(crate) snapshot_folder_formatted_answers: RefCell<VecDeque<Result<SnapshotOutcome, SnapshotError>>>,
    pub(crate) snapshot_folder_formatted_calls: RefCell<Vec<SnapshotFolderFormattedCall>>,
    pub(crate) folder_saved_state_answers: RefCell<VecDeque<Result<SavedState, SnapshotError>>>,
    pub(crate) folder_saved_state_calls: RefCell<Vec<FolderSavedStateCall>>,
    pub(crate) saved_paths_answers: RefCell<VecDeque<Result<Vec<SavedPath>, SnapshotError>>>,
    pub(crate) saved_paths_calls: RefCell<Vec<SavedPathsCall>>,
}
