//! sweep_folders: how a ref sweep sees each worktree git lists, from its presence.
//! No unit test: it reads each record and the filesystem. sweep_refs' header names the ZITs that cover it.

use gitio::{Git, Worktree};

use super::UnreachableFolder;
use crate::make::FolderError;
use crate::presence::{folder_presence, Presence};
use crate::teardown::Teardown;

/// The branches that stay checked out, the gone candidates (each its branch and Teardown), and the unreachable folders.
type SweepFolders = (Vec<String>, Vec<(String, Teardown)>, Vec<UnreachableFolder>);

/// Classifies each non-bare worktree of `worktrees` with folder_presence, in list order, into: the branches that
/// stay checked out (full names); the gone candidates, each its branch with the Teardown that would remove it; and
/// the folders it cannot reach. NotAFolder (no admin folder, or no Wuji record) is not a Wuji folder: its branch
/// stays checked out and it is neither named nor a candidate. Any other error (a record that cannot be read, Io, or
/// is not one Wuji writes, Record) is a fault of the store's own files, not of the folder's reach: it is returned,
/// never named unreachable (SPEC-folders WO-folders-8 "Three answers"). Unreachable names the folder with its why
/// and its path as git listed it, its branch checked out. Present keeps its branch checked out. Gone with a branch is
/// a candidate, its branch not checked out; a gone folder with no branch has nothing to join, so it is neither.
pub(crate) fn sweep_folders(
    git: &Git,
    worktrees: Vec<Worktree>,
) -> Result<SweepFolders, FolderError> {
    let mut checked_out = Vec::new();
    let mut gone = Vec::new();
    let mut unreachable = Vec::new();
    for worktree in worktrees {
        let presence = if worktree.bare { Ok(Presence::Present) } else { folder_presence(git, &worktree) };
        let why = match presence {
            Ok(Presence::Present) | Err(FolderError::NotAFolder { .. }) => None,
            Ok(Presence::Unreachable { why }) => Some(why),
            Err(e) => return Err(e),
            Ok(Presence::Gone { evidence }) => {
                // folder_presence answers Gone only for an entry with an admin folder.
                if let (Some(branch), Some(admin_dir)) = (&worktree.branch, &worktree.admin_dir) {
                    let teardown = Teardown {
                        path: worktree.path.clone(),
                        admin_dir: admin_dir.clone(),
                        gone: Some(evidence),
                        set_aside: None,
                    };
                    gone.push((branch.clone(), teardown));
                }
                continue;
            }
        };
        if let Some(why) = why {
            unreachable.push(UnreachableFolder {
                path: worktree.path.clone(),
                why,
            });
        }
        checked_out.extend(worktree.branch);
    }
    Ok((checked_out, gone, unreachable))
}
