use wuji_api::FileSystem;
use wuji_types::Worktree;

use super::{presence_at, Presence};
use crate::make::{not_a_folder, read_record_and_partners, FolderError};

pub fn folder_presence<G: ?Sized>(_git: &G, fs: &dyn FileSystem, worktree: &Worktree) -> Result<Presence, FolderError> {
    let Some(admin_dir) = &worktree.admin_dir else {
        return Err(not_a_folder(&worktree.path, "git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let Some(read) = read_record_and_partners(fs, admin_dir)? else {
        return Err(not_a_folder(&worktree.path, "a worktree with no Wuji folder record"));
    };
    Ok(presence_at(fs, &worktree.path, read.volume))
}
