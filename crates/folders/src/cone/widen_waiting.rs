use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitRepo, LogOps};

use super::{sparse_listed, unlisted_cone};
use wuji_types::{sparse_paths, ConeSet, FolderError, FolderKind, ListedRecord, LockWait, PlanError};
use crate::make::{folder_id, not_a_folder, read_listed_record, with_folder_lock};
use crate::plan::{cone_folders, is_whole};

pub fn widen_waiting<G: GitRepo + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    paths: &[String],
    wait: LockWait<'_>,
) -> Result<ConeSet, FolderError> {
    let asked = sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    if is_whole(&asked) {
        return Err(FolderError::Plan(PlanError {
            reason: "widen path \".\" is the whole tree: widen adds a path inside the tree".to_string(),
        }));
    }
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let id = folder_id(&git_dir)?;
    with_folder_lock(log, &id, &format!("folder:widen:{id}"), wait, || {
        let (record, _) = read_listed_record(fs, &git_dir)?
            .ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji folder record"))?;
        let base = match record {
            ListedRecord::Checkout(record) => record.base,
            ListedRecord::Folder(record) => match record.kind {
                FolderKind::Attempt(_) => {
                    return Err(FolderError::DifferentFolder { path: folder.to_path_buf(), existing: record })
                }
                FolderKind::Zone | FolderKind::Request => record.base,
            },
        };
        let tree = git.head(folder).map_err(FolderError::Git)?.1.unwrap_or(base);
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
