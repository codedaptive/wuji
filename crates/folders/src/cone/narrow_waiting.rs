//! Sets a request folder's cone back to what its record asks, or a zone folder's to the caller's paths, after a widen,
//! waiting the caller's bound for a held folders lock.
//! No unit test: it takes the folders lock, runs git and reads the record file; narrow_cone_tests, same_cone_tests
//! and cone_folders_tests cover its decisions. tests/folders/widen_narrow.rs covers it in a throwaway repository:
//! a request folder narrows to its record's work-order and needed paths whatever paths are given, a zone folder to
//! the paths given, a repeat changes nothing and leaves the index as it was, an edited file outside the new cone
//! stays on disk, and an attempt folder is refused with its record, index and cone unchanged. tests/folders/whole.rs
//! covers a whole request folder narrowed with no paths and a whole zone folder narrowed to ".", which stay whole, and
//! a whole zone folder narrowed to a sparse cone, refused with nothing changed.

use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::{narrow_cone, same_cone, sparse_listed, ConeSet};
use crate::make::{
    git_cone, narrow_whole_refusal, read_record_and_partners, turn_whole_refusal, with_folders_lock, FolderError,
};
use crate::plan::is_whole;

/// Sets the cone of the folder at `folder` to what its record asks, as the cone rule gives it (a top-level file
/// left out, a nested file as its parent folder): a request folder's work-order and needed paths, the caller's
/// `paths` ignored; a zone folder's `paths` as the caller gives them (the zone's paths, with each partner zone's
/// while its record has a merge), cleaned by zone_sparse_paths and refused as Plan, an empty list being git's empty
/// cone. Under the folders lock with widen_waiting's key, `folders:widen:<git dir>`: a live holder is waited for up to
/// `folders_wait`, then refused as Lock (a zero bound refuses at once); a dead holder's lock is taken over without
/// waiting. Under it: reads the folder's record, refusing a worktree with none as NotAFolder and an attempt folder
/// as DifferentFolder. The folder is whole when its record's
/// work-order or needed paths hold "." (SPEC-folders, "`.` is the whole tree"). A cone holding "." is the whole tree:
/// for a whole folder it runs nothing and answers ["."], changed false; a sparse folder is refused as Plan naming it
/// (turn_whole_refusal), with nothing changed. Any other cone of a whole folder is refused as Plan naming it
/// (narrow_whole_refusal), with nothing changed: narrow_waiting writes no record, and the record's "." keeps the folder whole;
/// set_zone_paths_waiting may make it sparse. For a sparse folder, when the sparse list already holds the same folders it
/// runs nothing and answers changed false, so a repeat is safe; else runs sparse_set. Answers the sparse list as read
/// after. Writes no record.
///
/// A file holding an edit outside the new cone stays where it is: git keeps it, and Wuji deletes nothing.
///
/// The caller runs oplog::recover first, as apply requires: with_folders_lock may apply a takeover op or
/// guard-removal ops.
pub fn narrow_waiting(
    git: &Git,
    folder: &Path,
    paths: &[String],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<ConeSet, FolderError> {
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    with_folders_lock(git, &common, &format!("folders:widen:{}", git_dir.display()), folders_wait, pids, || {
        let record = read_record_and_partners(&git_dir)?
            .ok_or_else(|| FolderError::NotAFolder {
                path: folder.to_path_buf(),
                reason: "a worktree with no Wuji folder record".to_string(),
            })?
            .record;
        let wanted = narrow_cone(folder, &record, paths)?;
        let whole_now = is_whole(record.work_order_paths.iter().chain(&record.needed_paths));
        match (is_whole(&wanted), whole_now) {
            (true, true) => return Ok(ConeSet { paths: vec![".".to_string()], changed: false }),
            (true, false) => return Err(turn_whole_refusal(folder)),
            (false, true) => return Err(narrow_whole_refusal(folder)),
            (false, false) => {}
        }
        let cone = git_cone(git, folder, &record.base, &wanted)?;
        let listed = sparse_listed(git, folder)?;
        if same_cone(&listed, &cone) {
            return Ok(ConeSet { paths: listed, changed: false });
        }
        git.sparse_set(folder, &cone).map_err(FolderError::Git)?;
        Ok(ConeSet { paths: sparse_listed(git, folder)?, changed: true })
    })
}
