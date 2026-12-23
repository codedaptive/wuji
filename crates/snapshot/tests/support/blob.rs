use super::Fixture;
use std::path::Path;
use wuji_api::GitObjects;
use wuji_types::Oid;

pub fn blob(f: &Fixture, tree: &Oid, path: &str) -> Vec<u8> {
    let id = f.git.tree_entry(tree, Path::new(path)).unwrap().unwrap_or_else(|| panic!("{path} is not in the tree"));
    f.git.object_bytes(&[id]).unwrap().remove(0)
}
