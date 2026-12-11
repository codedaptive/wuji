//! move_folder: move_folder_with_receipts for a caller with no receipts, so no untracked file in the way is
//! overwritten. Its tests are move_folder_with_receipts's (named in move_folder_with_receipts.rs).

use std::path::Path;

use gitio::{Git, Oid};

use super::move_folder_with_receipts;
use crate::make::FolderError;

/// Moves `folder` from tip `old` to tip `new` as move_folder_with_receipts does with a receipts predicate that
/// matches nothing: every untracked file in the way stays in the way.
pub fn move_folder(
    git: &Git,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    saved: bool,
    actor: &str,
    index_tree: Option<&Oid>,
) -> Result<(), FolderError> {
    move_folder_with_receipts(git, folder, old, new, saved, actor, index_tree, &|_| false)
}
