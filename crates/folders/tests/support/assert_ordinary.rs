use super::Fixture;
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitFolder};
use wuji_types::Oid;

pub fn assert_ordinary(f: &Fixture, folder: &Path, branch: &str, head: &Oid, cone: &[&str]) {
    let branch = format!("refs/heads/{branch}");
    let entry = f.git.worktree_list().unwrap().into_iter().find(|w| w.path == folder).unwrap();
    assert_eq!(entry.head.as_ref(), Some(head));
    assert_eq!(entry.branch.as_ref(), Some(&branch));
    assert_eq!(f.git.head(folder).unwrap(), (Some(branch), Some(head.clone())));
    let status = f.git.status_paths(folder).unwrap();
    assert!(status.changed.is_empty() && status.untracked.is_empty(), "{status:?}");
    assert_eq!(f.git.sparse_list(folder).unwrap(), cone.iter().map(PathBuf::from).collect::<Vec<_>>());
    assert_eq!(f.files.read(&folder.join("Cargo.toml")).unwrap().unwrap(), b"# root build file\n");
    assert_eq!(f.files.read(&folder.join("README")).unwrap().unwrap(), b"root file\n");
    assert!(f.files.entry(&folder.join("other")).unwrap().is_none());
}
