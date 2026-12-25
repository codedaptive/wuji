use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRepo};
use crate::cap_candidates::cap_candidates;
use crate::cap_mismatch::cap_mismatch;
use crate::cap_refusals::cap_refusals;
use crate::excludes_tree::excludes_tree;
use crate::file_size::file_size;
use wuji_types::{RefusedFile, SnapshotError};
use wuji_types::{Oid};
use std::collections::HashSet;
use std::path::PathBuf;

pub(crate) fn folder_tree<G>(
    git: &G,
    fs: &dyn FileSystem,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<(Oid, Oid, Vec<RefusedFile>), SnapshotError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + ?Sized,
{
    let folder = git.repo();
    let Some(head) = git.head(folder).map_err(SnapshotError::Git)?.1 else {
        return Err(SnapshotError::UnbornHead { folder: folder.to_path_buf() });
    };
    let full = excludes_tree(git, &head, extra_folders, &[])?;
    let sized = sized_changes(git, fs, &head, &full)?;
    let first = cap_refusals(&cap_candidates(&sized, None), size_cap);
    if first.is_empty() {
        return Ok((head, full, first));
    }
    let head_paths: HashSet<PathBuf> = git
        .changed_files(&git.tree_of_files(&[]).map_err(SnapshotError::Git)?, &head)
        .map_err(SnapshotError::Git)?
        .into_iter()
        .collect();
    let refused = cap_refusals(&cap_candidates(&sized, Some(&head_paths)), size_cap);
    if refused.is_empty() {
        return Ok((head, full, refused));
    }
    let capped = excludes_tree(git, &head, extra_folders, &refused)?;
    let mismatch = cap_mismatch(&refused, &git.changed_files(&full, &capped).map_err(SnapshotError::Git)?);
    if !mismatch.is_empty() {
        return Err(SnapshotError::CapMismatch { paths: mismatch });
    }
    Ok((head, capped, refused))
}

fn sized_changes<G: GitRepo + GitHistory + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    head: &Oid,
    full: &Oid,
) -> Result<Vec<(PathBuf, u64)>, SnapshotError> {
    let mut sized = Vec::new();
    for path in git.changed_files(head, full).map_err(SnapshotError::Git)? {
        if let Some(size) = file_size(fs, git.repo(), &path)? {
            sized.push((path, size));
        }
    }
    Ok(sized)
}
