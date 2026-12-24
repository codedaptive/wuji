use std::collections::BTreeMap;
use wuji_api::{GitHistory, GitObjects};
use wuji_types::Oid;

pub fn tree_with_files<G: GitObjects + GitHistory + ?Sized>(git: &G, base: &Oid, files: &[(String, Oid)]) -> Oid {
    let empty = git.tree_of_files(&[]).unwrap();
    let mut all = BTreeMap::new();
    for path in git.changed_files(&empty, base).unwrap() {
        let blob = git.tree_entry(base, &path).unwrap().unwrap();
        all.insert(path.to_str().unwrap().to_string(), blob);
    }
    all.extend(files.iter().cloned());
    git.tree_of_files(&all.into_iter().collect::<Vec<_>>()).unwrap()
}
