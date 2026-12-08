//! Widens a request or zone folder's cone for one run, recording nothing.
//! No unit test: it takes the folders lock, runs git and reads the record file; unlisted_cone_tests and
//! cone_folders_tests cover its decisions. tests/folders/widen_narrow.rs covers it in a throwaway repository:
//! widening adds the paths' folders (a top-level file left out), a repeat changes nothing and leaves the index as
//! it was, a path not in the repository is refused before any path is added, and an attempt folder is refused
//! with its record, index and cone unchanged; the record and needs.jsonl stay as they were.

use std::path::Path;

use gitio::Git;
use oplog::PidProbe;

use super::{sparse_listed, unlisted_cone, ConeSet};
use crate::make::{read_record_and_partners, with_folders_lock, FolderError};
use crate::plan::{cone_folders, sparse_paths, PlanError};
use crate::record::FolderKind;

/// Adds `paths` to the cone of the request or zone folder at `folder` for one run, as the cone rule gives them (a
/// top-level file left out, a nested file as its parent folder). Cleans the paths with sparse_paths first,
/// refusing a bad one as Plan before anything runs. Under the folders lock, keyed `folders:widen:<git dir>`: reads
/// the folder's record, refusing a worktree with none as NotAFolder and an attempt folder as DifferentFolder; asks
/// every path's kind of HEAD's commit (of the record's base when HEAD is unborn) and refuses a path absent from it
/// as Plan naming it, so every path is checked before the cone changes; then runs sparse_add of the folders
/// not already in the folder's sparse list nor under a folder in it. When there are none it runs nothing and
/// answers changed false, so a repeat is safe. Answers the sparse list as read after.
///
/// Records nothing: no needed path, no needs.jsonl line, no record write. Need is an agent's counted widening;
/// widen is the harness's, for one run, and narrow takes it back.
///
/// The caller runs oplog::recover first, as apply requires: with_folders_lock may apply a takeover op or
/// guard-removal ops.
pub fn widen(git: &Git, folder: &Path, paths: &[String], pids: &dyn PidProbe) -> Result<ConeSet, FolderError> {
    let asked = sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    with_folders_lock(git, &common, &format!("folders:widen:{}", git_dir.display()), pids, || {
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
        let listed = sparse_listed(git, folder)?;
        let added = unlisted_cone(&listed, &cone);
        if added.is_empty() {
            return Ok(ConeSet { paths: listed, changed: false });
        }
        git.sparse_add(folder, &added).map_err(FolderError::Git)?;
        Ok(ConeSet { paths: sparse_listed(git, folder)?, changed: true })
    })
}
