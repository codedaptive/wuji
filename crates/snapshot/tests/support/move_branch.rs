use super::{set_ref, Fixture};
use wuji_api::{GitFolder, GitObjects};
use wuji_types::Oid;

pub fn move_branch(f: &Fixture, tree: &Oid, message: &str) -> Oid {
    let (branch, parent) = f.git.head(&f.top).unwrap();
    let parent = parent.unwrap();
    let id = f.git.commit_tree(tree, std::slice::from_ref(&parent), message, None, None).unwrap();
    set_ref(f.git, &branch.unwrap(), Some(&parent), &id);
    id
}
