//! read_folder_records: the Wuji folders' paths, git dirs and folder records, read from git's worktree list in
//! one walk that ends at the first record its stop rule accepts.
//! Two callers: after_publish's read_named_zones, which never stops and gets every folder for the zones' folders and
//! open requests, and zone_pause's find_paused_zone, which stops at the zone's folder, so a worktree after it is
//! never read.
//! No sibling test: the walk runs git and reads the folders' records; crates/cli/tests/across_kits/after_publish/
//! requests.rs and refusals.rs cover it through after-publish (an unreadable record stops it, naming the folder; a
//! gone folder is skipped).

use std::path::PathBuf;

use folders::make::read_folder_record;
use folders::FolderRecord;
use gitio::Git;

/// Each worktree's path, git dir and folder record, in git's order, up to and including the first record `stop`
/// accepts (every one when it accepts none), skipping bare and prunable worktrees, those with no record (not a
/// Wuji folder), and gone ones: a git dir or record read that fails while the path does not exist (SPEC-cli 06).
/// Nothing here touches git's registration of a gone folder. The error is what failed, in the cli's words, naming
/// the folder; a worktree after the one `stop` accepts is not read, so it cannot fail the walk.
pub(crate) fn read_folder_records(
    git: &Git,
    stop: impl Fn(&FolderRecord) -> bool,
) -> Result<Vec<(PathBuf, PathBuf, FolderRecord)>, String> {
    let worktrees = git.worktree_list().map_err(|_| "git could not list the repository's worktrees".to_string())?;
    let mut records = Vec::new();
    for worktree in worktrees.into_iter().filter(|worktree| !worktree.bare && !worktree.prunable) {
        let folder = worktree.path.display().to_string();
        let read = git
            .git_dir(&worktree.path)
            .map_err(|_| format!("git could not find the git dir of {folder}"))
            .and_then(|git_dir| match read_folder_record(&git_dir) {
                Ok(record) => Ok(record.map(|record| (git_dir, record))),
                Err(_) => Err(format!("the folder record of {folder} cannot be read")),
            });
        match read {
            Ok(Some((git_dir, record))) => {
                let stops = stop(&record);
                records.push((worktree.path, git_dir, record));
                if stops {
                    break;
                }
            }
            Ok(None) => {}
            Err(_) if !worktree.path.exists() => {}
            Err(what) => return Err(what),
        }
    }
    Ok(records)
}
