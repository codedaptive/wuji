use super::{set_ref, Fixture};
use std::path::Path;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::Oid;

pub fn commit(f: &Fixture, folder: &Path, message: &str) -> Oid {
    let git = f.git.at(folder);
    let (branch, parent) = git.head(folder).unwrap();
    let parent = parent.unwrap();
    let tree = git.snapshot_tree_excluding(&parent, &[]).unwrap();
    let id = git.commit_tree(&tree, std::slice::from_ref(&parent), message, None, None).unwrap();
    set_ref(&git, &branch.unwrap(), Some(&parent), &id);
    git.set_index(folder, &tree).unwrap();
    id
}
