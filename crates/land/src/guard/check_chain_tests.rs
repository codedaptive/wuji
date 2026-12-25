// codechi:test zut
use git_memory::GitMemory;
use system_memory::Memory;
use wuji_api::{FileSystem, GitRepo};
use wuji_types::ChainError;

use super::check_chain::check_chain;

#[test]
fn check_chain_resolves_worktree_bare_and_hooks_dir() {
    let repo = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    let mut failures = Vec::new();
    for (name, chain, is_hooks_dir) in [
        ("bare relative", "repo-hooks", false),
        ("bare relative hooks", "hooks", true),
        ("bare absolute hooks", "absolute hooks", true),
    ] {
        let git = GitMemory::new(repo);
        git.make_bare();
        let fs = Memory::new();
        let hooks = git.hooks_path().unwrap();
        fs.create_dir_all(&hooks).unwrap();
        fs.create_dir_all(&git.common_dir().unwrap().join("repo-hooks")).unwrap();
        let chain = if chain == "absolute hooks" { hooks.to_str().unwrap() } else { chain };
        let result = check_chain(&git, &fs, chain);
        if (is_hooks_dir && !matches!(result, Err(ChainError::HooksDir { .. }))) || (!is_hooks_dir && !result.is_ok()) {
            failures.push(format!("{name}: {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
