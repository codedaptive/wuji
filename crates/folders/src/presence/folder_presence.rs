use wuji_api::FileSystem;
use wuji_types::{FolderError, Presence, Worktree};

use super::presence_at;
use crate::make::{not_a_folder, read_listed_record};

pub fn folder_presence(fs: &dyn FileSystem, worktree: &Worktree) -> Result<Presence, FolderError> {
    let Some(admin_dir) = &worktree.admin_dir else {
        return Err(not_a_folder(&worktree.path, "git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let (_, volume) = read_listed_record(fs, admin_dir)?
        .ok_or_else(|| not_a_folder(&worktree.path, "a worktree with no Wuji folder record"))?;
    Ok(presence_at(fs, &worktree.path, volume))
}
