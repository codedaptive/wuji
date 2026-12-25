use crate::landing::{resolution_pairs, Resolution};
use wuji_api::GitObjects;
use wuji_types::{GitError, LandError};

pub(crate) fn resolution_values<G: ?Sized + GitObjects>(
    git: &G,
    resolution: &Resolution,
) -> Result<Vec<(String, String)>, LandError> {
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
