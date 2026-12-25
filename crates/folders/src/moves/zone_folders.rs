use wuji_types::{FolderError, FolderRecord, ListedRecord, Worktree};

use crate::make::checkout_refusal;

pub(super) fn zone_folders(
    short: &str, listed: Vec<(Worktree, ListedRecord)>,
) -> Result<Vec<(Worktree, FolderRecord)>, FolderError> {
    let branch = format!("refs/heads/{short}");
    let mut folders = Vec::new();
    for (tree, record) in listed {
        match record {
            ListedRecord::Folder(folder) => folders.push((tree, folder)),
            ListedRecord::Checkout(checkout) if checkout.branch == branch => return Err(checkout_refusal(&tree.path)),
            ListedRecord::Checkout(_) => {}
        }
    }
    Ok(folders)
}
