use git_memory::GitMemory;
use std::path::PathBuf;
use wuji_api::GitObjects;
use wuji_types::Oid;

pub fn commit_paths(git: &GitMemory, parent: &Oid, changes: &[(&str, Option<&[u8]>)], message: &str) -> Oid {
    let mut blobs = Vec::new();
    let mut paths = Vec::new();
    for &(name, content) in changes {
        paths.push(PathBuf::from(name));
        if let Some(bytes) = content {
            blobs.push((name.into(), git.write_blob(bytes).unwrap()));
        }
    }
    let patch = git.tree_of_files(&blobs).unwrap();
    let tree = git.tree_with_paths_answered(parent, &patch, &paths).unwrap();
    git.commit_tree(&tree, std::slice::from_ref(parent), message, None, None).unwrap()
}
