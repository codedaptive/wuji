use super::{set_ref, Fixture};
use wuji_api::{GitFolder, GitObjects};
use wuji_types::Oid;

pub fn commit(f: &Fixture, message: &str) -> Oid {
    let (branch, parent) = f.git.head(&f.top).unwrap();
    let parent = parent.unwrap();
    let tree = f.git.snapshot_tree_excluding(&parent, &[]).unwrap();
    let id = f.git.commit_tree(&tree, std::slice::from_ref(&parent), message, None, None).unwrap();
    set_ref(f.git, &branch.unwrap(), Some(&parent), &id);
    f.git.set_index(&f.top, &tree).unwrap();
    id
}
