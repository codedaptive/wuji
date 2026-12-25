use wuji_api::FileSystem;
use wuji_types::{FolderError, Presence, Worktree};

use super::presence_at;
use crate::make::{not_a_folder, read_checkout_read, read_record_and_partners};

pub fn folder_presence(fs: &dyn FileSystem, worktree: &Worktree) -> Result<Presence, FolderError> {
    let Some(admin_dir) = &worktree.admin_dir else {
        return Err(not_a_folder(&worktree.path, "git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let volume = match read_record_and_partners(fs, admin_dir)? {
        Some(read) => read.volume,
        None => read_checkout_read(fs, admin_dir)?
            .ok_or_else(|| not_a_folder(&worktree.path, "a worktree with no Wuji folder record"))?
            .volume,
    };
    Ok(presence_at(fs, &worktree.path, volume))
}
