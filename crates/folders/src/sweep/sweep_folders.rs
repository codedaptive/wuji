use wuji_api::FileSystem;
use wuji_types::Worktree;

use super::UnreachableFolder;
use crate::make::FolderError;
use crate::presence::{folder_presence, Presence};
use crate::teardown::Teardown;

type SweepFolders = (Vec<String>, Vec<(String, Teardown)>, Vec<UnreachableFolder>);

pub(crate) fn sweep_folders<G: ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    worktrees: Vec<Worktree>,
) -> Result<SweepFolders, FolderError> {
    let mut checked_out = Vec::new();
    let mut gone = Vec::new();
    let mut unreachable = Vec::new();
    for worktree in worktrees {
        let presence = if worktree.bare { Ok(Presence::Present) } else { folder_presence(git, fs, &worktree) };
        let why = match presence {
            Ok(Presence::Present) | Err(FolderError::NotAFolder { .. }) => None,
            Ok(Presence::Unreachable { why }) => Some(why),
            Err(e) => return Err(e),
            Ok(Presence::Gone { evidence }) => {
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
