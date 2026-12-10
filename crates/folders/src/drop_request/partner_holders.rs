//! partner_holders: the request folders whose records name a request as a partner (SPEC-folders WO-folders-5 "Drop",
//! WO-folders-7).
//! No unit test: it runs git's worktree list and reads records from disk. tests/folders/drop.rs covers it:
//! present_partner_holder_prevents_drop and gone_partner_holder_prevents_drop, and every other case there finds none.

use std::path::PathBuf;

use gitio::Git;

use crate::make::{read_record_and_partners, FolderError};
use crate::record::FolderKind;

/// The path, as git lists it and in its order, of each worktree whose record is a request record naming `request` of
/// `zone` among its partners. Every listed entry counts whatever its presence, a gone one included, so each record
/// is read from the entry's admin folder; bare entries and entries with no admin folder (the main working copy) are
/// skipped, as are entries with no record. git's error is Git; a record that cannot be read is Io or Record.
pub(crate) fn partner_holders(git: &Git, zone: &str, request: &str) -> Result<Vec<PathBuf>, FolderError> {
    let mut holders = Vec::new();
    for worktree in git.worktree_list().map_err(FolderError::Git)? {
        let (false, Some(admin_dir)) = (worktree.bare, &worktree.admin_dir) else {
            continue;
        };
        let Some(read) = read_record_and_partners(admin_dir)? else {
            continue;
        };
        let names = read
            .partners
            .iter()
            .any(|p| p.zone == zone && p.request.as_deref() == Some(request));
        if read.record.kind == FolderKind::Request && names {
            holders.push(worktree.path);
        }
    }
    Ok(holders)
}
