use crate::{
    CommitPathsCall, FolderSavedStateCall, SaveCall, SaveFromSnapshotCall, SavedPathsCall, SnapshotFolderCall,
    SnapshotFolderFormattedCall, SnapshotMemory,
};
use std::path::PathBuf;
use wuji_api::SnapshotOps;
use wuji_types::{
    outside_path, CommitPathsFailure, CommitPathsOutcome, Formatter, Oid, SaveError, SaveOutcome, SaveRule, SavedPath,
    SavedState, SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget,
};

impl SnapshotOps for SnapshotMemory {
    fn commit_paths(
        &self, parent: &Oid, paths: &[PathBuf], message: &str,
    ) -> Result<CommitPathsOutcome, CommitPathsFailure> {
        self.calls.borrow_mut().push(CommitPathsCall {
            parent: parent.clone(),
            paths: paths.to_vec(),
            message: message.to_string(),
        });
        if let Some(error) = paths.iter().find_map(|path| outside_path(path)) {
            return Err(CommitPathsFailure::Paths(error));
        }
        if paths.is_empty() {
            return Ok(CommitPathsOutcome::Same);
        }
        self.answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("SnapshotMemory::commit_paths has no answer left"))
    }

    fn save(
        &self, target: &SnapshotTarget, sentence: &str, extra_folders: &[String], size_cap: u64, rule: &SaveRule,
    ) -> Result<SaveOutcome, SaveError> {
        self.save_calls.borrow_mut().push(SaveCall {
            target: target.clone(),
            sentence: sentence.to_string(),
            extra_folders: extra_folders.to_vec(),
            size_cap,
            rule: rule.clone(),
        });
        self.save_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("SnapshotMemory::save has no answer left"))
    }

    fn save_from_snapshot(
        &self, target: &SnapshotTarget, sentence: &str, built_on: &Oid, snap: SnapshotOutcome, rule: &SaveRule,
    ) -> Result<SavedWithSnapshot, SaveError> {
        self.save_from_snapshot_calls.borrow_mut().push(SaveFromSnapshotCall {
            target: target.clone(),
            sentence: sentence.to_string(),
            built_on: built_on.clone(),
            snap,
            rule: rule.clone(),
        });
        self.save_from_snapshot_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("SnapshotMemory::save_from_snapshot has no answer left"))
    }

    fn snapshot_folder(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64,
    ) -> Result<SnapshotOutcome, SnapshotError> {
        self.snapshot_folder_calls.borrow_mut().push(SnapshotFolderCall {
            target: target.clone(),
            extra_folders: extra_folders.to_vec(),
            size_cap,
        });
        self.snapshot_folder_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("SnapshotMemory::snapshot_folder has no answer left"))
    }

    fn snapshot_folder_formatted(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64, formatter: Option<&Formatter>,
    ) -> Result<SnapshotOutcome, SnapshotError> {
        self.snapshot_folder_formatted_calls.borrow_mut().push(SnapshotFolderFormattedCall {
            target: target.clone(),
            extra_folders: extra_folders.to_vec(),
            size_cap,
            formatter: formatter.cloned(),
        });
        self.snapshot_folder_formatted_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("SnapshotMemory::snapshot_folder_formatted has no answer left"))
    }

    fn folder_saved_state(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64,
    ) -> Result<SavedState, SnapshotError> {
        self.folder_saved_state_calls.borrow_mut().push(FolderSavedStateCall {
            target: target.clone(),
            extra_folders: extra_folders.to_vec(),
            size_cap,
        });
        self.folder_saved_state_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("SnapshotMemory::folder_saved_state has no answer left"))
    }

    fn saved_paths(&self, head_tree: &Oid, tree: &Oid) -> Result<Vec<SavedPath>, SnapshotError> {
        self.saved_paths_calls.borrow_mut().push(SavedPathsCall { head_tree: head_tree.clone(), tree: tree.clone() });
        self.saved_paths_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("SnapshotMemory::saved_paths has no answer left"))
    }
}
