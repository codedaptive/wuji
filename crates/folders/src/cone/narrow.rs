//! Sets a request folder's cone back to what its record asks, or a zone folder's to the caller's paths, after a widen.
//! No unit test: it takes the folders lock, runs git and reads the record file; narrow_cone_tests, same_cone_tests
//! and cone_folders_tests cover its decisions. tests/folders/widen_narrow.rs covers it in a throwaway repository:
//! a request folder narrows to its record's work-order and needed paths whatever paths are given, a zone folder to
//! the paths given, a repeat changes nothing and leaves the index as it was, an edited file outside the new cone
//! stays on disk, and an attempt folder is refused with its record, index and cone unchanged.

use std::path::Path;

use gitio::Git;
use oplog::PidProbe;

use super::{narrow_cone, same_cone, sparse_listed, ConeSet};
use crate::make::{git_cone, read_record_and_partners, with_folders_lock, FolderError};

/// Sets the cone of the folder at `folder` to what its record asks, as the cone rule gives it (a top-level file
/// left out, a nested file as its parent folder): a request folder's work-order and needed paths, the caller's
/// `paths` ignored; a zone folder's `paths` as the caller gives them (the zone's paths, with each partner zone's
/// while its record has a merge), cleaned by sparse_paths and refused as Plan. Under the folders lock with
/// widen's key, `folders:widen:<git dir>`: reads the folder's record, refusing a worktree with none as NotAFolder
/// and an attempt folder as DifferentFolder; when the sparse list already holds the same folders it runs nothing
/// and answers changed false, so a repeat is safe; else runs sparse_set. Answers the sparse list as read after.
/// Writes no record.
///
/// A file holding an edit outside the new cone stays where it is: git keeps it, and Wuji deletes nothing.
///
/// The caller runs oplog::recover first, as apply requires: with_folders_lock may apply a takeover op or
/// guard-removal ops.
pub fn narrow(git: &Git, folder: &Path, paths: &[String], pids: &dyn PidProbe) -> Result<ConeSet, FolderError> {
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    with_folders_lock(git, &common, &format!("folders:widen:{}", git_dir.display()), pids, || {
        let record = read_record_and_partners(&git_dir)?
            .ok_or_else(|| FolderError::NotAFolder {
                path: folder.to_path_buf(),
                reason: "a worktree with no Wuji folder record".to_string(),
            })?
            .record;
        let cone = git_cone(git, folder, &record.base, &narrow_cone(folder, &record, paths)?)?;
        let listed = sparse_listed(git, folder)?;
        if same_cone(&listed, &cone) {
            return Ok(ConeSet { paths: listed, changed: false });
        }
        git.sparse_set(folder, &cone).map_err(FolderError::Git)?;
        Ok(ConeSet { paths: sparse_listed(git, folder)?, changed: true })
    })
}
