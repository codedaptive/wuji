// codechi:test zit
use git_memory::GitMemory;
use land::{
    check_chain, decide_chained_hook, guard_chain_status, guard_install_chained, read_guard_chain,
    read_guard_config, ChainError, GuardChainState, GuardError, GuardVerdict, LandRefs,
};
use std::path::Path;
use system_memory::Memory;
use wuji_api::FileSystem;

const USER: &[u8] = b"#!/bin/sh\necho user\n";

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

#[test]
fn chain_install() {
    for chain in [Some("repo-hooks"), None] {
        let git = GitMemory::new("/repo");
        let fs = Memory::new();
        let hooks = Path::new("/repo/.git/hooks");
        for name in ["pre-commit", "commit-msg", "pre-push", "README"] {
            fs.write_whole(&Path::new("/repo/repo-hooks").join(name), USER).unwrap();
        }
        fs.create_dir_all(Path::new("/repo/repo-hooks/post-merge")).unwrap();
        for iteration in 0..2 {
            guard_install_chained(&git, &fs, &refs(), chain, &[]).unwrap();
            let expected: &[(&str, &[u8])] = &[
                ("reference-transaction", b"#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n"),
                ("pre-push", b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n"),
                ("pre-commit", b"#!/bin/sh\nexec ccwuji guard-hook pre-commit \"$@\"\n"),
                ("commit-msg", b"#!/bin/sh\nexec ccwuji guard-hook commit-msg \"$@\"\n"),
            ];
            for (index, (name, bytes)) in expected.iter().enumerate() {
                let path = hooks.join(name);
                let present = index < 2 || chain.is_some();
                assert_eq!(fs.read(&path).unwrap().as_deref(), if present { Some(*bytes) } else { None }, "{name}, {chain:?}, {iteration}");
                if present { assert!(fs.runnable(&path), "{name}, {chain:?}, {iteration}"); }
            }
            assert_eq!(fs.read(&hooks.join("README")).unwrap(), None);
            assert_eq!(fs.entry(&hooks.join("post-merge")).unwrap(), None);
            let config: &[u8] = if chain.is_some() {
                b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"chain\":\"repo-hooks\"}\n"
            } else {
                b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n"
            };
            assert_eq!(fs.read(Path::new("/repo/.git/wuji/guard.json")).unwrap().as_deref(), Some(config));
            assert_eq!(read_guard_chain(&git, &fs).unwrap().as_deref(), chain);
            let actual = read_guard_config(&git, &fs).unwrap().unwrap();
            assert_eq!(actual.origin_branch, "main");
            assert_eq!(actual.integration_branch, "integration");
            assert_eq!(actual.remote, "origin");
        }
    }
}

#[test]
fn chain_install_refuses_foreign_hook_without_writes() {
    let git = GitMemory::new("/repo");
    let fs = Memory::new();
    fs.write_whole(Path::new("/repo/repo-hooks/pre-commit"), USER).unwrap();
    let foreign = Path::new("/repo/.git/hooks/pre-commit");
    fs.write_whole(foreign, USER).unwrap();
    assert!(matches!(guard_install_chained(&git, &fs, &refs(), Some("repo-hooks"), &[]),
        Err(GuardError::ForeignHook { path }) if path == foreign));
    assert_eq!(fs.read(foreign).unwrap().as_deref(), Some(USER));
    assert_eq!(fs.read(Path::new("/repo/.git/wuji/guard.json")).unwrap(), None);
    for name in ["reference-transaction", "pre-push"] {
        assert_eq!(fs.read(&Path::new("/repo/.git/hooks").join(name)).unwrap(), None, "{name}");
    }
}

#[test]
fn chain_check_hooks_dir_and_other_paths() {
    let git = GitMemory::new("/repo");
    let fs = Memory::new();
    fs.create_dir_all(Path::new("/repo/.git/hooks")).unwrap();
    fs.create_dir_all(Path::new("/repo/repo-hooks")).unwrap();
    for (chain, same) in [("/repo/.git/hooks", true), ("repo-hooks", false), ("nowhere", false)] {
        let result = check_chain(&git, &fs, chain);
        if same {
            assert!(matches!(result, Err(ChainError::HooksDir { .. })), "{chain}");
        } else {
            assert!(result.is_ok(), "{chain}: {result:?}");
        }
        assert_eq!(fs.read(Path::new("/repo/.git/wuji/guard.json")).unwrap(), None, "{chain}");
    }
}

#[test]
fn chain_status_installed_and_new_hook() {
    for chain in [Some("repo-hooks"), None] {
        let git = GitMemory::new("/repo");
        let fs = Memory::new();
        fs.write_whole(Path::new("/repo/repo-hooks/pre-commit"), USER).unwrap();
        guard_install_chained(&git, &fs, &refs(), chain, &[]).unwrap();
        assert_eq!(guard_chain_status(&git, &fs).unwrap(), GuardChainState { chain: chain.map(str::to_string), unrun: vec![] });
        fs.write_whole(Path::new("/repo/repo-hooks/post-merge"), USER).unwrap();
        let unrun = if chain.is_some() { vec!["post-merge".into()] } else { vec![] };
        assert_eq!(guard_chain_status(&git, &fs).unwrap(), GuardChainState { chain: chain.map(str::to_string), unrun });
    }
}

#[test]
fn chain_runnable_files_and_verdicts() {
    let refuse = GuardVerdict::Refuse { why: "refused".into(), owner: "land".into(), next: "join".into() };
    let allow = GuardVerdict::Allow;
    let cases = [
        ("executable", "pre-commit", "exec", None, true),
        #[cfg(unix)]
        ("not executable", "pre-commit", "nonexec", None, false),
        #[cfg(unix)]
        ("symlink", "pre-commit", "link", None, true),
        ("missing", "pre-commit", "missing", None, false),
        ("directory", "pre-commit", "directory", None, false),
        ("refused", "pre-commit", "exec", Some(&refuse), false),
        ("allowed", "pre-push", "exec", Some(&allow), true),
    ];
    for (label, name, kind, verdict, selected) in cases {
        let fs = Memory::new();
        let path = Path::new("/repo/repo-hooks").join(name);
        match kind {
            "exec" => fs.write_whole_executable(&path, USER).unwrap(),
            "nonexec" => fs.write_whole(&path, USER).unwrap(),
            "link" => {
                let target = Path::new("/repo/repo-hooks/target");
                fs.write_whole_executable(target, USER).unwrap();
                fs.make_link(target, &path);
            }
            "directory" => fs.create_dir_all(&path).unwrap(),
            "missing" => {},
            _ => unreachable!(),
        }
        assert_eq!(
            decide_chained_hook(name, verdict, Some("repo-hooks"), Path::new("/repo"), |path| fs.runnable(path)),
            if selected { Some(path) } else { None },
            "{label}"
        );
    }
}
