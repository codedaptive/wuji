//! resolution_pairs: the name and value pairs of a landing on a resolution's `land` op, from the blobs already read.
//! resolution_pairs_tests covers it.

use gitio::Oid;
use std::path::PathBuf;

/// `("resolution", <commit>)`, then `("resolved <path>", <blob>)` for each path in the order given, its value `none`
/// where the resolution has no file there.
pub(crate) fn resolution_pairs(commit: &Oid, blobs: &[(PathBuf, Option<Oid>)]) -> Vec<(String, String)> {
    let resolved = blobs.iter().map(|(path, blob)| {
        let value = blob.as_ref().map_or_else(|| "none".to_string(), Oid::to_string);
        (format!("resolved {}", path.display()), value)
    });
    std::iter::once(("resolution".to_string(), commit.to_string())).chain(resolved).collect()
}
