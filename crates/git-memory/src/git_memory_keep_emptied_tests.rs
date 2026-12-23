// codechi:test zut
use crate::impl_git_history_replay_tests::{branches, replay_tip};
use crate::GitMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRepo};

#[test]
fn keep_emptied() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let other = git.at(Path::new("other"));
    let (base, onto, tip) = branches(&git);
    git.keep_emptied();
    for (name, handle) in [("refs/heads/topic", &git), ("refs/heads/other", &other)] {
        let new = replay_tip(handle, &base, &onto, tip.clone(), name);
        assert_ne!(new, onto, "{name}");
        let info = handle.commit_info(&new).unwrap();
        assert_eq!(info.parents, std::slice::from_ref(&onto), "{name}");
        assert_eq!(info.tree, git.tree_of(&onto).unwrap(), "{name}");
    }
}
