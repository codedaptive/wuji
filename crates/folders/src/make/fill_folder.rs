//! Finishes a new folder whose worktree exists: its lock file, its record with its volume and partners, then its
//! files.
//! No unit test: it writes files and runs git. tests/folders/make.rs covers a made folder carrying the lock file and
//! a record naming its volume. The integration group is to cover: after fill_folder the folder's git dir holds the
//! record and the folder holds the cone's folders and the root files only. tests/folders/root_files.rs covers a cone
//! holding top-level files; tests/folders/whole.rs covers a whole cone: every file, no sparse list, status clean.

use std::path::Path;

use gitio::Git;

use super::write_folder_lock::write_folder_lock;
use super::{git_cone, write_folder_record, FolderError};
use crate::plan::is_whole;
use crate::presence::volume_of;
use crate::record::{FolderRecord, RecordRead, RequestPartner};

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
        return git.sparse_off(path).map_err(FolderError::Git);
    }
    git.sparse_set(path, &git_cone(git, path, &record.base, cone)?).map_err(FolderError::Git)
}
