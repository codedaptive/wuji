use std::path::Path;

use wuji_api::{FileSystem, GitRepo};

use super::read_record_and_partners::read_record_and_partners;
use super::{not_a_folder, write_folder_record};
use wuji_types::{FolderError, FolderKind, FolderRecord, RecordedBase};
use crate::plan::check_partner;
use crate::record::RecordRead;

pub fn rewrite_request_base<G: GitRepo + ?Sized>(git: &G, fs: &dyn FileSystem, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError> {
    for partner in &base.partners {
        check_partner(partner).map_err(FolderError::Plan)?;
    }
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let Some(RecordRead { record: existing, volume, .. }) = read_record_and_partners(fs, &git_dir)? else {
        return Err(not_a_folder(folder, "a worktree with no Wuji folder record"));
    };
    match existing.kind {
        FolderKind::Zone => {
            return Err(FolderError::ZoneFolder {
                path: folder.to_path_buf(),
                zone: existing.zone,
            })
        }
        FolderKind::Attempt(k) => return Err(FolderError::AttemptFolder { path: folder.to_path_buf(), k }),
        FolderKind::Request => {}
    }
    let record = FolderRecord {
        base: base.base.clone(),
        ..existing
    };
    let read = RecordRead { record, volume, partners: base.partners.clone(), merge: None };
    write_folder_record(fs, &git_dir, &read)?;
    Ok(read.record)
}
