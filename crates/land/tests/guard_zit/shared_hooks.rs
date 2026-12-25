// codechi:test zit
use git_memory::GitMemory;
use land::{check_hooks_path, guard_status};
use std::path::Path;
use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::HookState;

#[test]
fn check_hooks_path_unset() {
    let git = GitMemory::new("/repo");
    assert!(check_hooks_path(&git).is_ok());
}

#[test]
fn guard_status_hooks_path_unset() {
    let git = GitMemory::new("/repo");
    let fs = Memory::new();
    let status = guard_status(&git, &fs).unwrap();
    assert_eq!(status.shared, None);
    assert_eq!(status.relative, None);
    assert_eq!(status.hooks_dir, Path::new("/repo/.git/hooks"));
    assert_eq!(status.reference_transaction, HookState::Missing);
    assert_eq!(status.pre_push, HookState::Missing);
    assert_eq!(fs.list(Path::new("/repo/.git/hooks")).unwrap(), None);
    assert_eq!(fs.read(Path::new("/repo/.git/wuji/guard.json")).unwrap(), None);
}
