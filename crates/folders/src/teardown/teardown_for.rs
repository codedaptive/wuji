//! teardown_for: the Teardown for one listed worktree, from its presence.
//! No unit test: it reads the record and the filesystem. Covered by the removal, sweep and attempts ZITs in
//! tests/folders/, and the remove_every ZITs in tests/folders/remove_every.rs.

use gitio::{Git, Worktree};

use super::Teardown;
use crate::make::FolderError;
use crate::presence::{folder_presence, Presence};

/// The Teardown for `worktree`, from folder_presence: Present has no evidence; Gone carries its evidence; Unreachable
/// is FolderUnreachable naming the folder and why, so nothing of it is torn down. folder_presence's errors pass
/// through (NotAFolder for an entry with no admin folder or no Wuji record, Io, Record).
pub(crate) fn teardown_for(git: &Git, worktree: &Worktree) -> Result<Teardown, FolderError> {
    let gone = match folder_presence(git, worktree)? {
        Presence::Present => None,
        Presence::Gone { evidence } => Some(evidence),
        Presence::Unreachable { why } => {
            return Err(FolderError::FolderUnreachable {
                path: worktree.path.clone(),
                why,
            })
        }
    };
    // folder_presence answers Ok only for an entry with an admin folder; the fallback keeps that rule without a panic.
    let Some(admin_dir) = worktree.admin_dir.clone() else {
        return Err(FolderError::NotAFolder {
            path: worktree.path.clone(),
            reason: "git keeps no admin folder for it, so it is not a Wuji folder".to_string(),
        });
    };
    Ok(Teardown {
        path: worktree.path.clone(),
        admin_dir,
        gone,
        set_aside: None,
    })
}
