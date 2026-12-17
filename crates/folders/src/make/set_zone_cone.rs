use std::path::Path;

use gitio::{Git, Oid};

use super::git_cone_at::git_cone_at;
use super::{git_cone, FolderError};
use crate::plan::is_whole;
use crate::record::FolderRecord;

/// Refresh uses HEAD. A restart already has the new index but its branch still points at the old tree.
pub(crate) fn set_zone_cone(
    git: &Git,
    folder: &Path,
    record: &FolderRecord,
    target: Option<&Oid>,
) -> Result<(), FolderError> {
    let paths = &record.work_order_paths;
    if is_whole(paths) {
        return git.sparse_off(folder).map_err(FolderError::Git);
    }
    let cone = match target {
        Some(tree) => git_cone_at(git, tree, paths)?,
        None => git_cone(git, folder, &record.base, paths)?,
    };
    git.sparse_set(folder, &cone).map_err(FolderError::Git)
}
