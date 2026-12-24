use crate::GitMemory;
use wuji_api::GitObjects;
use wuji_types::Oid;

pub(crate) fn tree(git: &GitMemory, text: &str) -> Oid {
    let blob = git.write_blob(text.as_bytes()).unwrap();
    git.tree_of_files(&[("file".into(), blob)]).unwrap()
}
