use wuji_api::{FileSystem, FoldersOps, GitFolder, GitRepo};
use wuji_types::{FolderKind, FolderRecord};

use super::{read_zone_pause, PausedZone};
use crate::folder_records::read_folder_records;

pub fn find_paused_zone<G, F>(git: &G, folders: &F, fs: &dyn FileSystem, zone: &str) -> Result<Option<PausedZone>, String>
where
    G: GitFolder + GitRepo + ?Sized,
    F: FoldersOps + ?Sized,
{
    let is_zone_folder = |record: &FolderRecord| record.kind == FolderKind::Zone && record.zone == zone;
    let records = read_folder_records(git, folders, is_zone_folder)?;
    match records.last() {
        Some((path, git_dir, record)) if is_zone_folder(record) => read_zone_pause(fs, git_dir, path),
        _ => Ok(None),
    }
}
