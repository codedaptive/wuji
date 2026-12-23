use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::Oid;

use super::{git_cone, git_cone_at, refill_cone, FolderError};
use crate::plan::is_whole;
use crate::record::FolderRecord;

pub(crate) fn set_zone_cone<G: GitFolder + ?Sized>(
    git: &G,
    folder: &Path,
    record: &FolderRecord,
    target: Option<&Oid>,
) -> Result<(), FolderError> {
    let paths = match target {
        Some(_) => &record.work_order_paths,
        None => &refill_cone(record)?,
    };
    if is_whole(paths) {
        return git.sparse_off(folder).map_err(FolderError::Git);
    }
    let cone = match target {
        Some(tree) => git_cone_at(git, tree, paths)?,
        None => git_cone(git, folder, &record.base, paths)?,
    };
    git.sparse_set(folder, &cone).map_err(FolderError::Git)
}
