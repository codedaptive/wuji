use super::Fixture;
use wuji_api::{GitHistory, GitObjects};
use wuji_types::Oid;

pub fn tree_names(f: &Fixture, tree: &Oid) -> Vec<String> {
    let empty = f.git.tree_of_files(&[]).unwrap();
    let names = f.git.changed_files(&empty, tree).unwrap();
    names.into_iter().map(|name| name.to_str().unwrap().to_owned()).collect()
}
