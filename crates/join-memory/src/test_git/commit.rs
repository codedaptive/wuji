use git_memory::GitMemory;
use wuji_api::GitObjects;
use wuji_types::Oid;

pub(crate) fn commit(git: &GitMemory, file: &str) -> Oid {
    let blob = git.write_blob(file.as_bytes()).unwrap();
    let tree = git.tree_of_files(&[(file.to_string(), blob)]).unwrap();
    git.commit_tree(&tree, &[], "commit\n", None, None).unwrap()
}
