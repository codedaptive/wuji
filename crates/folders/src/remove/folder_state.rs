//! folder_state: a folder's branch, tip and record, read where remove_set_aside can read them for its presence.
//! No unit test: it runs git and reads the record. tests/folders/removal.rs covers it through remove_set_aside, present and
//! gone.

use std::path::{Path, PathBuf};

use gitio::{Git, Oid, Worktree};

use crate::make::{read_folder_record, FolderError};
use crate::record::FolderRecord;

/// The full branch name HEAD names, its commit and the folder record of `folder`, whose listed entry is
/// `worktree`. Present (`gone` false): HEAD and tip from git.head on the folder, the record from its git dir. Gone:
/// HEAD and tip from the entry, the record from `admin_dir`, since the folder cannot be asked. A HEAD with no branch,
/// a branch with no commit, or no record is NotAFolder naming `folder`; git's errors are Git, the record's Io or
/// Record.
pub(crate) fn folder_state(
    git: &Git,
    folder: &Path,
    worktree: &Worktree,
    admin_dir: &Path,
    gone: bool,
) -> Result<(String, Oid, FolderRecord), FolderError> {
    let not_a_folder = |reason: &str| FolderError::NotAFolder {
        path: folder.to_path_buf(),
        reason: reason.to_string(),
    };
    let (head, tip, record_dir): (_, _, PathBuf) = if gone {
        (worktree.branch.clone(), worktree.head.clone(), admin_dir.to_path_buf())
    } else {
        let (head, tip) = git.head(folder).map_err(FolderError::Git)?;
        (head, tip, git.git_dir(folder).map_err(FolderError::Git)?)
    };
    let head = head.ok_or_else(|| not_a_folder("its HEAD names no branch"))?;
    let tip = tip.ok_or_else(|| not_a_folder("its branch has no commit"))?;
    let record = read_folder_record(&record_dir)?.ok_or_else(|| not_a_folder("a worktree with no Wuji folder record"))?;
    Ok((head, tip, record))
}
