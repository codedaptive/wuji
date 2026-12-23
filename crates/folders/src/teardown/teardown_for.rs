use wuji_api::FileSystem;
use wuji_types::Worktree;

use super::Teardown;
use crate::make::{not_a_folder, FolderError};
use crate::presence::{folder_presence, Presence};

pub(crate) fn teardown_for<G: ?Sized>(git: &G, fs: &dyn FileSystem, worktree: &Worktree) -> Result<Teardown, FolderError> {
    let gone = match folder_presence(git, fs, worktree)? {
        Presence::Present => None,
        Presence::Gone { evidence } => Some(evidence),
        Presence::Unreachable { why } => {
            return Err(FolderError::FolderUnreachable {
                path: worktree.path.clone(),
                why,
            })
        }
    };
    let Some(admin_dir) = worktree.admin_dir.clone() else {
        return Err(not_a_folder(
            &worktree.path,
            "git keeps no admin folder for it, so it is not a Wuji folder",
        ));
    };
    Ok(Teardown {
        path: worktree.path.clone(),
        admin_dir,
        gone,
        set_aside: None,
    })
}
