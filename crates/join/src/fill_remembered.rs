use wuji_api::{FileSystem, GitRepo, GitObjects};
use crate::read_resolution::read_resolution;
use crate::resolution::resolution_key_at::resolution_key_at;
use wuji_types::{GitError, JoinError, Oid, TreeEntryKind};
use std::path::{Path, PathBuf};

pub(crate) fn fill_remembered<G: ?Sized + GitRepo + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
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
        match remembered_blob(git, fs, [parent, running_tip, commit], tree, &path, &mut common)? {
            Some(fill) => fills.push(fill),
            None => kept.push(path),
        }
    }
    if fills.is_empty() {
        return Ok((tree.clone(), kept));
    }
    Ok((git.tree_with_blobs(tree, &fills)?, kept))
}

fn remembered_blob<G: ?Sized + GitRepo + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    [base, ours, theirs]: [&Oid; 3],
    tree: &Oid,
    path: &Path,
    common: &mut Option<PathBuf>,
) -> Result<Option<(String, Oid)>, GitError> {
    let Some(name) = path.to_str() else {
        return Ok(None);
    };
    let Some(key) = resolution_key_at(git, base, ours, theirs, path)? else {
        return Ok(None);
    };
    if !matches!(git.tree_entry_kind(tree, path)?, Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile)) {
        return Ok(None);
    }
    let common = match common {
        Some(dir) => dir,
        None => common.insert(git.common_dir()?),
    };
    let Some(blob) = read_resolution(fs, common, &key) else {
        return Ok(None);
    };
    if git.object_bytes(std::slice::from_ref(&blob)).is_err() {
        return Ok(None);
    }
    Ok(Some((name.to_string(), blob)))
}
