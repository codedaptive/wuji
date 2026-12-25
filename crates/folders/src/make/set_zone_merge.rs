use std::path::Path;

use wuji_api::{FileSystem, GitRepo};

use super::{not_a_folder, read_record_and_partners, write_folder_record, zone_merge_check};
use wuji_types::{FolderError, RecordedBase};
use crate::record::RecordRead;

pub fn set_zone_merge<G: GitRepo + ?Sized>(git: &G, fs: &dyn FileSystem, folder: &Path, merge: Option<&RecordedBase>) -> Result<(), FolderError> {
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let read = read_record_and_partners(fs, &git_dir)?.ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji folder record"))?;
    zone_merge_check(folder, &read.record, merge)?;
    if read.merge.as_ref() == merge {
        return Ok(());
    }
    write_folder_record(fs, &git_dir, &RecordRead { merge: merge.cloned(), ..read })
}
