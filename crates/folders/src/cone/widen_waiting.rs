use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::{sparse_listed, unlisted_cone, ConeSet};
use crate::make::{folder_id, read_record_and_partners, with_folder_lock, FolderError};
use crate::plan::{cone_folders, is_whole, sparse_paths, PlanError};
use crate::record::FolderKind;

pub fn widen_waiting(
    git: &Git,
    folder: &Path,
    paths: &[String],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<ConeSet, FolderError> {
    let asked = sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    if is_whole(&asked) {
        return Err(FolderError::Plan(PlanError {
            reason: "widen path \".\" is the whole tree: widen adds a path inside the tree".to_string(),
        }));
    }
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let id = folder_id(&git_dir)?;
    with_folder_lock(git, &common, &id, &format!("folder:widen:{id}"), folders_wait, pids, || {
        let record = read_record_and_partners(&git_dir)?
            .ok_or_else(|| FolderError::NotAFolder {
                path: folder.to_path_buf(),
                reason: "a worktree with no Wuji folder record".to_string(),
            })?
            .record;
        if let FolderKind::Attempt(_) = record.kind {
            return Err(FolderError::DifferentFolder { path: folder.to_path_buf(), existing: record });
        }
        let tree = git.head(folder).map_err(FolderError::Git)?.1.unwrap_or(record.base);
        let cone = cone_folders(&asked, |path| match git.path_kind(&tree, Path::new(path)) {
            Ok(None) => Err(FolderError::Plan(PlanError {
                reason: format!("widen path {path:?} is not in the repository at {tree}"),
            })),
            kind => kind.map_err(FolderError::Git),
        })?;
        if !git.is_sparse(folder).map_err(FolderError::Git)? {
            return Ok(ConeSet { paths: vec![".".to_string()], changed: false });
        }
        let listed = sparse_listed(git, folder)?;
        let added = unlisted_cone(&listed, &cone);
        if added.is_empty() {
            return Ok(ConeSet { paths: listed, changed: false });
        }
        git.sparse_add(folder, &added).map_err(FolderError::Git)?;
        Ok(ConeSet { paths: sparse_listed(git, folder)?, changed: true })
    })
}
