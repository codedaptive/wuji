// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitHistory, GitRepo};
use wuji_types::GitError;

#[test]
fn replay_unavailable() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let other = git.at(&git.repo().join("other"));
    let error = GitError::refusal(vec!["replay".into()], "probe failed");
    git.replay_unavailable();
    git.fail_once("replay_available", error.clone());
    for (case, handle, expected) in [
        ("injected failure first", &git, Err(error)),
        ("other handle", &other, Ok(false)),
        ("still false", &git, Ok(false)),
    ] {
        assert_eq!(handle.replay_available(), expected, "{case}");
    }
}
