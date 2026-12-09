//! fill_remembered: a conflicted replay step's paths filled from the remembered-resolutions store (SPEC-join
//! WO-join-5). No unit test: it reads the store from real files. The integration tests in
//! tests/resolution/remembered.rs cover it: the same three blobs filled, a different theirs, a path added on both
//! sides, a stored blob the repository lacks and a store entry that does not read.

use crate::read_resolution::read_resolution;
use crate::replay_git::ReplayGit;
use crate::resolution_key_at::resolution_key_at;
use crate::JoinError;
use gitio::{GitError, Oid, TreeEntryKind};
use std::path::{Path, PathBuf};

/// `tree` (merge_tree's conflicted tree of `commit` onto `running_tip` from `parent`) with each of `files` whose
/// three blobs have a remembered resolution set to that resolution's blob, and the paths still conflicted, in their
/// order. A path stays conflicted when it has no key (a side has no blob there), when `tree` does not hold it as a
/// file or executable file (tree_with_blobs refuses a path the tree lacks or holds as a link, folder or nested
/// repository), when it is not unicode, when the store has no readable entry for its key, or when the remembered blob
/// does not read. The common dir is asked once, at the first path that has a key and could be filled. No fill:
/// `tree` and `files` as given, and tree_with_blobs is not called.
///
/// Any object_bytes error on the remembered blob reads as unknown, not as a failure: the pinned ccvcslib answers a
/// missing object (git_stored_contents.rs:17-18, Failed) and an ordinary git failure (reply_error.rs, Failed; it maps
/// only NotAWorkingCopy and Unavailable apart) alike, the spec asks only that a blob the repository lacks be unknown,
/// and a real git failure still surfaces at a later git call (resolve's folder-tree build or its record, whichever
/// runs first).
pub(crate) fn fill_remembered(
    git: &impl ReplayGit,
    parent: &Oid,
    running_tip: &Oid,
    commit: &Oid,
    tree: &Oid,
    files: Vec<PathBuf>,
) -> Result<(Oid, Vec<PathBuf>), JoinError> {
    let mut common = None;
    let mut fills = Vec::new();
    let mut kept = Vec::new();
    for path in files {
        match remembered_blob(git, [parent, running_tip, commit], tree, &path, &mut common)? {
            Some(fill) => fills.push(fill),
            None => kept.push(path),
        }
    }
    if fills.is_empty() {
        return Ok((tree.clone(), kept));
    }
    Ok((git.tree_with_blobs(tree, &fills)?, kept))
}

/// The (path, remembered blob) to fill at `path`, or None to keep it conflicted, as fill_remembered says; `common`
/// holds the common dir once asked.
fn remembered_blob(
    git: &impl ReplayGit,
    [base, ours, theirs]: [&Oid; 3],
    tree: &Oid,
    path: &Path,
    common: &mut Option<PathBuf>,
) -> Result<Option<(String, Oid)>, GitError> {
    let Some(key) = resolution_key_at(git, base, ours, theirs, path)? else {
        return Ok(None);
    };
    if !matches!(git.tree_entry_kind(tree, path)?, Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile)) {
        return Ok(None);
    }
    let Some(name) = path.to_str() else {
        return Ok(None);
    };
    let common = match common {
        Some(dir) => dir,
        None => common.insert(git.common_dir()?),
    };
    let Some(blob) = read_resolution(common, &key) else {
        return Ok(None);
    };
    if git.object_bytes(std::slice::from_ref(&blob)).is_err() {
        return Ok(None);
    }
    Ok(Some((name.to_string(), blob)))
}
