use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::{CheckoutRecord, FolderError, Oid, Worktree};

use super::folder_head;
use crate::make::not_a_folder;

pub(crate) fn checkout_head<G: GitFolder + ?Sized>(
    git: &G,
    folder: &Path,
    worktree: &Worktree,
    gone: bool,
    record: &CheckoutRecord,
) -> Result<(String, Oid), FolderError> {
    let (head, tip) = folder_head(git, folder, worktree, gone)?;
    if head != record.branch {
        return Err(not_a_folder(
            folder,
            &format!("its HEAD is on {head}, not its checkout branch {}", record.branch),
        ));
    }
    Ok((head, tip))
}
