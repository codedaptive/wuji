use wuji_api::GitFolder;
use crate::folder_excludes::folder_excludes;
use wuji_types::{RefusedFile, SnapshotError};
use wuji_types::{Oid};

pub(crate) fn excludes_tree<G>(
    git: &G,
    head: &Oid,
    extra_folders: &[String],
    refused: &[RefusedFile],
) -> Result<Oid, SnapshotError>
where
    G: GitFolder + ?Sized,
{
    git.snapshot_tree_excluding(head, &folder_excludes(extra_folders, refused)?).map_err(SnapshotError::Git)
}
