// codechi:test zut
use std::path::Path;

use git_memory::GitMemory;
use system_memory::Memory;
use wuji_api::FileSystem;

use super::chain_hooks::chain_hooks;

#[test]
fn chain_hooks_resolves_worktree_bare_and_absolute() {
    let repo = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    let absolute = if cfg!(windows) { r"C:\elsewhere\hooks" } else { "/elsewhere/hooks" };
    let cases: [(&str, bool, Option<&str>, Option<&str>, &[&str]); 2] = [
        ("no chain", false, None, None, &[]),
        ("bare absolute", true, Some(absolute), Some("commit-msg"), &["commit-msg"]),
    ];
    let mut failures = Vec::new();
    for (name, bare, chain, hook, expected) in cases {
        let git = GitMemory::new(repo);
        if bare { git.make_bare(); }
        let fs = Memory::new();
        if let Some(hook) = hook {
            fs.write_whole(&Path::new(absolute).join(hook), b"user hook").unwrap();
        }
        let result = chain_hooks(&git, &fs, chain);
        if !matches!(&result, Ok(actual) if actual.as_slice() == expected) {
            failures.push(format!("{name}: expected {expected:?}, got {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
