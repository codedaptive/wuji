use wuji_api::GitObjects;
use crate::resolution::resolution_name::resolution_name;
use wuji_types::{GitError, Oid, TreeEntryError};
use std::path::Path;

pub(crate) fn resolution_key_at<G: ?Sized + GitObjects>(
    git: &G,
    base: &Oid,
    ours: &Oid,
    theirs: &Oid,
    path: &Path,
) -> Result<Option<String>, GitError> {
    let mut blobs = Vec::with_capacity(3);
    for tree in [base, ours, theirs] {
        match git.tree_entry_typed(tree, path) {
            Ok(Some(blob)) => blobs.push(blob),
            Ok(None) | Err(TreeEntryError::NotABlob { .. }) => return Ok(None),
            Err(TreeEntryError::Git(error)) => return Err(error),
        }
    }
    Ok(resolution_name(blobs.first(), blobs.get(1), blobs.get(2)))
}
