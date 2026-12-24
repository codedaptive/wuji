use git_memory::GitMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub(crate) fn test_git() -> GitMemory {
    GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" })
}

pub(crate) fn commit(git: &GitMemory, file: &str) -> Oid {
    let blob = git.write_blob(file.as_bytes()).unwrap();
    let tree = git.tree_of_files(&[(file.to_string(), blob)]).unwrap();
    git.commit_tree(&tree, &[], "commit\n", None, None).unwrap()
}

pub(crate) fn set_ref(git: &GitMemory, refname: &str, id: &Oid) {
    let update = RefUpdate { refname: refname.into(), old: None, new: id.clone() };
    assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}

pub(crate) fn oid(digit: &str) -> Oid {
    Oid::parse(&digit.repeat(40)).unwrap()
}

pub(crate) fn none(_: &Path) -> bool {
    false
}
