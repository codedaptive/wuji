//! resolution_values: the values a landing on a resolution's `land` op records (SPEC-land 03, "A landing on a
//! resolution").
//! No unit test: it reads the resolution's tree with git; resolution_pairs_tests covers the values it builds. Covered
//! by the landing_zit tests resolution.rs resolved_landing_records_tree_state_op_and_attribution and
//! killed_resolved_landing_resumes_with_values_via_plain_landing.

use crate::landing::{resolution_pairs, LandError, Resolution};
use gitio::{Git, GitError};

/// Reads the resolution commit's tree (gitio tree_of) and the blob it holds at each resolved path (gitio
/// tree_entry_typed), and pairs them with resolution_pairs. A git failure is Git; a resolved path that names a
/// folder or a submodule in that tree is Git too, as gitio's GitError of the NotABlob refusal.
pub(crate) fn resolution_values(git: &Git, resolution: &Resolution) -> Result<Vec<(String, String)>, LandError> {
    let tree = git.tree_of(&resolution.commit).map_err(LandError::Git)?;
    let blobs = resolution
        .paths
        .iter()
        .map(|path| {
            let blob = git.tree_entry_typed(&tree, path).map_err(|error| LandError::Git(GitError::from(error)))?;
            Ok((path.clone(), blob))
        })
        .collect::<Result<Vec<_>, LandError>>()?;
    Ok(resolution_pairs(&resolution.commit, &blobs))
}
