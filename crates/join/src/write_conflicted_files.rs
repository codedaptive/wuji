use wuji_api::{GitObjects, GitFolder};
use crate::classify_conflicted::classify_conflicted;
use crate::conflicted_entry::ConflictedEntry;
use crate::JoinRunError;
use wuji_types::Oid;
use std::path::{Path, PathBuf};

type Sorted = (Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>);

pub fn write_conflicted_files<G: ?Sized + GitObjects + GitFolder>(
    git: &G,
    folder: &Path,
    tree: &Oid,
    files: Vec<PathBuf>,
) -> Result<Sorted, JoinRunError> {
    let mut written = Vec::new();
    let mut absent = Vec::new();
    let mut gitlinks = Vec::new();
    for file in files {
        match classify_conflicted(&file, git.tree_entry_typed(tree, &file)).map_err(JoinRunError::Git)? {
            ConflictedEntry::Write => written.push(file),
            ConflictedEntry::Absent => absent.push(file),
            ConflictedEntry::Gitlink => gitlinks.push(file),
        }
    }
    if !written.is_empty() {
        git.write_blob_paths(folder, tree, &written).map_err(JoinRunError::Git)?;
    }
    Ok((written, absent, gitlinks))
}
