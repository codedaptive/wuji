//! Finishes a new folder whose worktree exists: its lock file, its record with its volume and partners, then its
//! files.
//! No unit test: it writes files and runs git. tests/folders/make.rs covers a made folder carrying the lock file and
//! a record naming its volume. The integration group is to cover: after fill_folder the folder's git dir holds the
//! record and the folder holds the cone's folders and the root files only. tests/folders/root_files.rs covers a cone
//! holding top-level files; tests/folders/whole.rs covers a whole cone: every file, no sparse list, status clean.

use std::path::Path;

use gitio::{FolderMoveOutcome, Git};

use super::write_folder_lock::write_folder_lock;
use super::{git_cone, write_folder_record, FolderError};
use crate::plan::is_whole;
use crate::presence::volume_of;
use crate::record::{FolderRecord, RecordRead, RequestPartner};

/// Reads the volume of the worktree at `path` (volume_of; a failure is Io naming `path`), writes git's lock file
/// into its git dir (write_folder_lock), then writes `record` with that volume, `partners` and no merge
/// (write_folder_record),
/// then fills it. A whole `cone` (holding ".") is filled with every path of the tree (worktree_fill), with no
/// sparse checkout, then its index refreshed by folder_move_with_receipts from the record's base to itself with a
/// receipts matcher that matches nothing (a path in the way is MoveRefused naming it). Otherwise its sparse paths
/// are set to git_cone of `cone` (top-level files left out, nested files as their parent folder), which fills it;
/// an empty result is set as it is, which leaves the top-level files only.
/// The record keeps `cone` as given. The lock goes before the record, so a folder this makes with a record is locked; the record goes before the
/// files, so an interrupted fill leaves a folder a repeat recognizes. A repeat fills an interrupted sparse fill again
/// through refill_folder; it does not refill an interrupted whole fill, since refill_folder leaves a whole folder as
/// it is.
pub(crate) fn fill_folder(
    git: &Git,
    path: &Path,
    record: &FolderRecord,
    partners: &[RequestPartner],
    cone: &[String],
) -> Result<(), FolderError> {
    let git_dir = git.git_dir(path).map_err(FolderError::Git)?;
    let volume = volume_of(path).map_err(|source| FolderError::Io { path: path.to_path_buf(), source })?;
    write_folder_lock(&git_dir)?;
    let read = RecordRead { record: record.clone(), volume: Some(volume), partners: partners.to_vec(), merge: None };
    write_folder_record(&git_dir, &read)?;
    if is_whole(cone) {
        git.worktree_fill(path).map_err(FolderError::Git)?;
        // worktree_fill leaves the index without the files' stat data, so git would take every file as edited and
        // keep clean files outside a later, narrower cone. A move from the base to itself refreshes the index and
        // changes no file.
        return match git
            .folder_move_with_receipts(path, &record.base, &record.base, &|_| false)
            .map_err(FolderError::Git)?
        {
            FolderMoveOutcome::Moved => Ok(()),
            FolderMoveOutcome::Refused(paths) => Err(FolderError::MoveRefused { path: path.to_path_buf(), paths }),
        };
    }
    git.sparse_set(path, &git_cone(git, path, &record.base, cone)?).map_err(FolderError::Git)
}
