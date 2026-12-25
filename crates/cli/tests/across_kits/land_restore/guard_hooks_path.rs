// codechi:test rit
use super::guard_world::{GuardWorld, PRE_PUSH, REFERENCE_TRANSACTION, USER};
use land::{check_chain, guard_chain_status, read_guard_chain, read_guard_config};
use std::fs;
use wuji_system::System;
use wuji_types::{ChainError, GuardChainState, GuardError};

#[test]
fn chain_install_and_repeat() {
    let world = GuardWorld::new();
    let chain = world.chain_folder();
    for name in ["pre-commit", "commit-msg", "pre-push", "README"] {
        fs::write(chain.join(name), USER).unwrap();
    }
    fs::create_dir(chain.join("post-merge")).unwrap();
    let hooks: [(&str, &[u8]); 4] = [
        ("reference-transaction", REFERENCE_TRANSACTION),
        ("pre-push", PRE_PUSH),
        ("pre-commit", b"#!/bin/sh\nexec ccwuji guard-hook pre-commit \"$@\"\n"),
        ("commit-msg", b"#!/bin/sh\nexec ccwuji guard-hook commit-msg \"$@\"\n"),
    ];
    for iteration in 0..2 {
        world.install(Some("repo-hooks")).unwrap();
        for (name, expected) in hooks {
            let path = world.hooks.join(name);
            assert_eq!(fs::read(&path).unwrap(), expected, "{name}, install {iteration}");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o755, "{name}");
            }
        }
        assert!(!world.hooks.join("README").exists());
        assert!(!world.hooks.join("post-merge").exists());
        assert_eq!(
            fs::read(world.config()).unwrap(),
            b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\
              \"chain\":\"repo-hooks\"}\n"
        );
        assert_eq!(read_guard_chain(&world.git, &System).unwrap().as_deref(), Some("repo-hooks"));
        let actual = read_guard_config(&world.git, &System).unwrap().unwrap();
        assert_eq!(actual.origin_branch, "main");
        assert_eq!(actual.integration_branch, "integration");
        assert_eq!(actual.remote, "origin");
    }
}

#[test]
fn chain_install_without_chain() {
    let world = GuardWorld::new();
    world.install(None).unwrap();
    assert_eq!(
        fs::read(world.config()).unwrap(),
        b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n"
    );
    assert_eq!(read_guard_chain(&world.git, &System).unwrap(), None);
}

#[test]
fn chain_install_refuses_foreign_hook_without_writes() {
    let world = GuardWorld::new();
    fs::write(world.chain_folder().join("pre-commit"), USER).unwrap();
    let foreign = world.hooks.join("pre-commit");
    fs::write(&foreign, USER).unwrap();
    let result = world.install(Some("repo-hooks"));
    assert!(matches!(&result, Err(GuardError::ForeignHook { path }) if *path == foreign), "{result:?}");
    assert_eq!(fs::read(foreign).unwrap(), USER);
    assert!(!world.config().exists());
    for name in ["reference-transaction", "pre-push"] {
        assert!(!world.hooks.join(name).exists(), "{name}");
    }
}

#[test]
fn chain_check_hooks_dir_and_other_paths() {
    let world = GuardWorld::new();
    world.chain_folder();
    for (chain, same) in [
        (world.hooks.to_str().unwrap(), true),
        ("custom-hooks", true),
        ("./custom-hooks/", true),
        ("repo-hooks", false),
        ("nowhere", false),
    ] {
        let result = check_chain(&world.git, &System, chain);
        if same {
            assert!(matches!(result, Err(ChainError::HooksDir { .. })), "{chain}: {result:?}");
        } else {
            assert!(result.is_ok(), "{chain}: {result:?}");
        }
        assert!(!world.config().exists(), "{chain}");
    }
}

#[test]
fn chain_status_installed_and_new_hook() {
    let world = GuardWorld::new();
    let chain = world.chain_folder();
    fs::write(chain.join("pre-commit"), USER).unwrap();
    world.install(Some("repo-hooks")).unwrap();
    assert_eq!(
        guard_chain_status(&world.git, &System).unwrap(),
        GuardChainState { chain: Some("repo-hooks".into()), unrun: vec![] }
    );
    fs::write(chain.join("post-merge"), USER).unwrap();
    assert_eq!(
        guard_chain_status(&world.git, &System).unwrap(),
        GuardChainState { chain: Some("repo-hooks".into()), unrun: vec!["post-merge".into()] }
    );
    let other = GuardWorld::new();
    other.install(None).unwrap();
    assert_eq!(guard_chain_status(&other.git, &System).unwrap(), GuardChainState { chain: None, unrun: vec![] });
}
