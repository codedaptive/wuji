// codechi:test rit
//! Chained guard hooks in disposable repositories with a shared hooks path.

use super::fixture::{refs, Fixture, USER};
use land::{
    chain_file_runnable, check_chain, decide_chained_hook, guard_chain_status, guard_install_chained,
    read_guard_chain, read_guard_config, ChainError, GuardChainState, GuardError,
    GuardVerdict,
};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};

#[test]
fn chain_install_and_repeat() {
    let fixture = Fixture::new();
    let chain = fixture.repo.path.join("repo-hooks");
    fs::create_dir(&chain).unwrap();
    for name in ["pre-commit", "commit-msg", "pre-push", "README"] {
        fs::write(chain.join(name), USER).unwrap();
    }
    fs::create_dir(chain.join("post-merge")).unwrap();
    let hooks: [(&str, &[u8]); 4] = [
        ("reference-transaction", b"#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n"),
        ("pre-push", b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n"),
        ("pre-commit", b"#!/bin/sh\nexec ccwuji guard-hook pre-commit \"$@\"\n"),
        ("commit-msg", b"#!/bin/sh\nexec ccwuji guard-hook commit-msg \"$@\"\n"),
    ];
    let config = fixture.repo.path.join(".git/wuji/guard.json");
    for iteration in 0..2 {
        guard_install_chained(&fixture.git, &refs(), Some("repo-hooks")).unwrap();
        for (name, expected) in hooks {
            let path = fixture.hooks.join(name);
            assert_eq!(fs::read(&path).unwrap(), expected, "{name}, install {iteration}");
            #[cfg(unix)]
            assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o755, "{name}");
        }
        assert!(!fixture.hooks.join("README").exists());
        assert!(!fixture.hooks.join("post-merge").exists());
        assert_eq!(
            fs::read(&config).unwrap(),
            b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\
              \"chain\":\"repo-hooks\"}\n"
        );
        assert_eq!(read_guard_chain(&fixture.git).unwrap().as_deref(), Some("repo-hooks"));
        let actual = read_guard_config(&fixture.git).unwrap().unwrap();
        assert_eq!(actual.origin_branch, "main");
        assert_eq!(actual.integration_branch, "integration");
        assert_eq!(actual.remote, "origin");
    }
}

#[test]
fn chain_install_without_chain() {
    let fixture = Fixture::new();
    guard_install_chained(&fixture.git, &refs(), None).unwrap();
    assert_eq!(
        fs::read(fixture.repo.path.join(".git/wuji/guard.json")).unwrap(),
        b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n"
    );
    assert_eq!(read_guard_chain(&fixture.git).unwrap(), None);
}

#[test]
fn chain_install_refuses_foreign_hook_without_writes() {
    let fixture = Fixture::new();
    let chain = fixture.repo.path.join("repo-hooks");
    fs::create_dir(&chain).unwrap();
    fs::write(chain.join("pre-commit"), USER).unwrap();
    let foreign = fixture.hooks.join("pre-commit");
    fs::write(&foreign, USER).unwrap();
    let result = guard_install_chained(&fixture.git, &refs(), Some("repo-hooks"));
    assert!(matches!(result, Err(GuardError::ForeignHook { path }) if path == foreign));
    assert_eq!(fs::read(foreign).unwrap(), USER);
    assert!(!fixture.repo.path.join(".git/wuji/guard.json").exists());
    for name in ["reference-transaction", "pre-push"] {
        assert!(!fixture.hooks.join(name).exists(), "{name}");
    }
}

#[test]
fn chain_check_hooks_dir_and_other_paths() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.repo.path.join("repo-hooks")).unwrap();
    let absolute = fixture.hooks.to_str().unwrap();
    for (chain, same) in [
        (absolute, true),
        ("custom-hooks", true),
        ("./custom-hooks/", true),
        ("repo-hooks", false),
        ("nowhere", false),
    ] {
        let result = check_chain(&fixture.git, chain);
        if same {
            assert!(matches!(result, Err(ChainError::HooksDir { .. })), "{chain}");
        } else {
            assert!(result.is_ok(), "{chain}: {result:?}");
        }
        assert!(!fixture.repo.path.join(".git/wuji/guard.json").exists(), "{chain}");
    }
}

#[test]
fn chain_status_installed_and_new_hook() {
    let fixture = Fixture::new();
    let chain = fixture.repo.path.join("repo-hooks");
    fs::create_dir(&chain).unwrap();
    fs::write(chain.join("pre-commit"), USER).unwrap();
    guard_install_chained(&fixture.git, &refs(), Some("repo-hooks")).unwrap();
    assert_eq!(
        guard_chain_status(&fixture.git).unwrap(),
        GuardChainState { chain: Some("repo-hooks".into()), unrun: vec![] }
    );
    fs::write(chain.join("post-merge"), USER).unwrap();
    assert_eq!(
        guard_chain_status(&fixture.git).unwrap(),
        GuardChainState { chain: Some("repo-hooks".into()), unrun: vec!["post-merge".into()] }
    );
    let other = Fixture::new();
    guard_install_chained(&other.git, &refs(), None).unwrap();
    assert_eq!(guard_chain_status(&other.git).unwrap(), GuardChainState { chain: None, unrun: vec![] });
}

#[test]
fn chain_runnable_files_and_verdicts() {
    let refuse = GuardVerdict::Refuse { why: "refused".into(), owner: "land".into(), next: "join".into() };
    let allow = GuardVerdict::Allow;
    let cases = [
        ("executable", "pre-commit", "exec", None, true, true),
        #[cfg(unix)]
        ("not executable", "pre-commit", "nonexec", None, false, false),
        ("missing", "pre-commit", "missing", None, false, false),
        ("directory", "pre-commit", "directory", None, false, false),
        #[cfg(unix)]
        ("symlink", "pre-commit", "symlink", None, true, true),
        ("refused", "pre-commit", "exec", Some(&refuse), true, false),
        ("allowed", "pre-push", "exec", Some(&allow), true, true),
    ];
    for (label, name, kind, verdict, runnable, selected) in cases {
        let fixture = Fixture::new();
        let chain = fixture.repo.path.join("repo-hooks");
        fs::create_dir(&chain).unwrap();
        let path = chain.join(name);
        match kind {
            "exec" | "nonexec" => {
                fs::write(&path, USER).unwrap();
                #[cfg(unix)]
                fs::set_permissions(&path, fs::Permissions::from_mode(if kind == "exec" { 0o755 } else { 0o644 }))
                    .unwrap();
            }
            "directory" => fs::create_dir(&path).unwrap(),
            #[cfg(unix)]
            "symlink" => {
                let target = chain.join("target");
                fs::write(&target, USER).unwrap();
                fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
                symlink(target, &path).unwrap();
            }
            "missing" => {}
            _ => unreachable!(),
        }
        assert_eq!(chain_file_runnable(&path), runnable, "{label}");
        assert_eq!(
            decide_chained_hook(name, verdict, Some("repo-hooks"), &fixture.repo.path, chain_file_runnable),
            if selected { Some(path) } else { None },
            "{label}"
        );
    }
}
