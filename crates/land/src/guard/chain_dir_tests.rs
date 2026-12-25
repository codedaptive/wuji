// codechi:test zut
use std::path::Path;

use git_memory::GitMemory;
use system_memory::Memory;
use wuji_api::GitRepo;

use super::chain_dir::chain_dir;

#[test]
fn chain_dir_resolves_worktree_bare_and_absolute() {
    let repo = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    let absolute = if cfg!(windows) { r"C:\elsewhere\hooks" } else { "/elsewhere/hooks" };
    let worktree = GitMemory::new(repo);
    let bare = GitMemory::new(repo);
    bare.make_bare();
    let cases = [
        ("worktree relative", &worktree, "repo-hooks", Path::new(repo).join("repo-hooks")),
        ("bare relative", &bare, "repo-hooks", bare.common_dir().unwrap().join("repo-hooks")),
        ("bare absolute", &bare, absolute, Path::new(absolute).to_path_buf()),
    ];
    let mut failures = Vec::new();
    for (name, git, chain, expected) in cases {
        let result = chain_dir(git, &Memory::new(), chain);
        if !matches!(&result, Ok(actual) if actual == &expected) {
            failures.push(format!("{name}: expected {expected:?}, got {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
