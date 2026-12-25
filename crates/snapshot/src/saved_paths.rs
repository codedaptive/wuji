use wuji_api::{GitFolder, GitHistory};
use crate::saved_list::saved_list;
use wuji_types::{SavedPath, SnapshotError};
use wuji_types::{Oid};

pub fn saved_paths<G>(
    git: &G,
    head_tree: &Oid,
    tree: &Oid,
) -> Result<Vec<SavedPath>, SnapshotError>
where
    G: GitHistory + GitFolder + ?Sized,
{
    let mut entries = Vec::new();
    for path in git.changed_files(head_tree, tree).map_err(SnapshotError::Git)? {
        let before = git.path_kind(head_tree, &path).map_err(SnapshotError::Git)?;
        let after = git.path_kind(tree, &path).map_err(SnapshotError::Git)?;
        entries.push((path, before, after));
    }
    Ok(saved_list(entries))
}
