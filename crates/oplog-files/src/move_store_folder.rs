use std::fs;
use std::path::Path;

use super::{
    decide_folder_action, move_old_files, rename_lost_race, FolderAction, FolderMoved, RenameError,
    NEW_STORE_FOLDER, OLD_STORE_FOLDER,
};

pub fn move_store_folder(common: &Path) -> Result<FolderMoved, RenameError> {
    let old = common.join(OLD_STORE_FOLDER);
    let new = common.join(NEW_STORE_FOLDER);
    let new_there = new.exists();
    let folder = match decide_folder_action(old.is_dir(), new_there) {
        FolderAction::BothThere => return Err(RenameError::BothFolders { old, new }),
        FolderAction::Nothing => false,
        FolderAction::Move => match fs::rename(&old, &new) {
            Ok(()) => true,
            Err(_) if rename_lost_race(old.exists(), new.exists()) => true,
            Err(source) => return Err(RenameError::Io { path: old, source }),
        },
    };
    Ok(FolderMoved { folder, ..move_old_files(common)? })
}
