// codechi:test rit
use super::guard_world::{GuardWorld, USER};
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use wuji_api::FileSystem;
use wuji_system::System;
use wuji_types::decide_chained_hook;

#[test]
fn a_chain_hook_that_links_to_an_executable_file_is_chosen() {
    let world = GuardWorld::new();
    let chain = world.chain_folder();
    let target = chain.join("target");
    fs::write(&target, USER).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
    let hook = chain.join("pre-commit");
    symlink(target, &hook).unwrap();
    assert!(System.runnable(&hook));
    assert_eq!(
        decide_chained_hook("pre-commit", None, Some("repo-hooks"), &world.repo.path, |path| System.runnable(path)),
        Some(hook)
    );
}
