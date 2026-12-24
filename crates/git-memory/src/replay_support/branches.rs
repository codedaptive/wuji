use crate::GitMemory;
use super::tree;
use wuji_api::GitObjects;
use wuji_types::Oid;

pub(crate) fn branches(git: &GitMemory) -> (Oid, Oid, Oid) {
    let base = git.commit_tree(&tree(git, "base"), &[], "base", None, None).unwrap();
    let changed = tree(git, "changed");
    let child = |message| git.commit_tree(&changed, std::slice::from_ref(&base), message, None, None).unwrap();
    let onto = child("onto");
    let emptied = child("topic");
    (base, onto, emptied)
}
