//! Gives a zone's standing folder a new list of paths: its record and its cone; waiting a bounded time for a held
//! folders lock.
//! No unit test: it takes the folders lock, runs git and reads and writes the record file; zone_paths_record_tests
//! and skip_refill_tests cover its decisions. tests/folders/zone_paths.rs covers it in a throwaway repository:
//! widening and narrowing replace the record's work-order paths, clear its needed paths and set the cone, and a
//! repeat with the same paths changes nothing; a request folder, a plain worktree and a folder with unmerged
//! entries are refused with nothing changed; a modified tracked file and an untracked file under a dropped path
//! stay on disk. tests/folders/whole.rs covers "." given to a sparse folder, refused with nothing changed, and to a
//! whole folder, which keeps its files and a local edit, then sparse paths given to it.
//! tests/folders/folders_wait.rs covers the bound through make_request_folder_waiting, which takes the same lock.

use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::skip_refill::skip_refill;
use super::{
    git_cone, read_record_and_partners, turn_whole_refusal, with_folders_lock, write_folder_record, zone_paths_record,
    FolderError,
};
use crate::plan::{is_whole, zone_sparse_paths};
use crate::record::{FolderRecord, RecordRead};

/// Sets the zone folder at `folder` to hold `paths`: the zone's paths, its in-repo dependencies and the root build
/// files, given by the caller and cleaned by zone_sparse_paths, which takes an empty list as the empty cone (the
/// top-level files only) and refuses a bad path as Plan before anything runs.
/// Under the folders lock, keyed `folders:zone-paths:<git dir>` (a lock held by a live process is waited for up to
/// `folders_wait`, then refused as FolderError::Lock with nothing changed; zero refuses at once; a dead holder is
/// taken over without waiting): reads the folder's record with its volume and
/// merge, refusing a worktree with none as NotAFolder and a record that is not a zone folder's as DifferentFolder;
/// refuses paths holding "." (the whole tree) for a folder whose record is not whole, with turn_whole_refusal, since
/// a sparse folder is not turned whole in place; refuses a folder whose index has unmerged entries as NotSaved; then
/// writes the record with work_order_paths set to the cleaned paths and needed_paths cleared, keeping the volume and
/// merge it read, unless it already says so. A whole folder given "." again keeps its files as they are and runs no
/// sparse checkout; otherwise the cone is set to git_cone of those paths (top-level files left out, nested files as
/// their parent folder), which also turns a whole folder sparse. Every refusal before the record is written leaves the
/// record, index and files as they were; a git failure after it leaves the record naming the new paths, and a
/// repeat with the same paths finishes the cone. Returns the record as it now is.
///
/// For zone folders only. Moving the folder to zone/<zone>'s tip is not its job: cli's after-publish move does
/// that.
///
/// The record is written first, so an interrupted call leaves a record naming the new paths, and a repeat with the
/// same paths finishes it: the record is left unchanged and the cone set again, which is safe to repeat.
///
/// A path the new list drops leaves the cone, but git keeps modified or untracked files under it: the folder
/// keeps them on disk, and Wuji deletes nothing.
///
/// The caller runs oplog::recover first, as apply requires: with_folders_lock may apply a takeover op or
/// guard-removal ops.
pub fn set_zone_paths_waiting(
    git: &Git,
    folder: &Path,
    paths: &[String],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<FolderRecord, FolderError> {
    let cone = zone_sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    with_folders_lock(git, &common, &format!("folders:zone-paths:{}", git_dir.display()), folders_wait, pids, || {
        let read = read_record_and_partners(&git_dir)?.ok_or_else(|| FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "a worktree with no Wuji folder record".to_string(),
        })?;
        let record = zone_paths_record(folder, &read.record, &cone)?;
        let whole = is_whole(&cone);
        if whole && !is_whole(read.record.work_order_paths.iter().chain(&read.record.needed_paths)) {
            return Err(turn_whole_refusal(folder));
        }
        if skip_refill(&git.status_paths(folder).map_err(FolderError::Git)?) {
            return Err(FolderError::NotSaved {
                path: folder.to_path_buf(),
            });
        }
        if record != read.record {
            write_folder_record(&git_dir, &RecordRead { record: record.clone(), ..read })?;
        }
        if whole {
            return Ok(record);
        }
        git.sparse_set(folder, &git_cone(git, folder, &record.base, &record.work_order_paths)?)
            .map_err(FolderError::Git)?;
        Ok(record)
    })
}
