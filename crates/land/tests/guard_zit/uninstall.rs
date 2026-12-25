// codechi:test zit
use git_memory::GitMemory;
use land::{guard_install_chained, guard_status, guard_uninstall};
use std::io::{self, ErrorKind};
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::FileSystem;
use wuji_types::{GuardError, HookState, LandRefs};

const USER: &[u8] = b"#!/bin/sh\necho user\n";
const OLD_PRE_PUSH: &[u8] = b"#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\n";

#[test]
fn guard_uninstall_cases() {
    for (case, chain, corrupt) in [("installed", false, false), ("chained", true, false), ("corrupt", false, true)] {
        let git = GitMemory::new("/repo");
        let fs = Memory::new();
        let hooks = Path::new("/repo/.git/hooks");
        let config = Path::new("/repo/.git/wuji/guard.json");
        let chain_dir = Path::new("/repo/repo-hooks");
        if chain {
            for name in ["pre-commit", "commit-msg"] {
                fs.write_whole(&chain_dir.join(name), USER).unwrap();
            }
        }
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        guard_install_chained(&git, &fs, &refs, chain.then_some("repo-hooks"), &[]).unwrap();
        if case == "installed" {
            fs.write_whole(&hooks.join("pre-push"), OLD_PRE_PUSH).unwrap();
            fs.write_whole(&hooks.join("pre-commit"), USER).unwrap();
        }
        if corrupt {
            fs.write_whole(config, b"not json\n").unwrap();
        }

        let removed = guard_uninstall(&git, &fs).unwrap();
        let expected = if chain {
            vec!["commit-msg", "pre-commit", "pre-push", "reference-transaction"]
        } else {
            vec!["pre-push", "reference-transaction"]
        };
        assert_eq!(removed.removed, expected, "{case}");
        assert_eq!(removed.chain.as_deref(), chain.then_some("repo-hooks"), "{case}");
        assert_eq!(removed.hooks_path, None, "{case}");
        assert_eq!(removed.shared, None, "{case}");
        for name in &expected {
            assert_eq!(fs.read(&hooks.join(name)).unwrap(), None, "{case}: {name}");
        }
        assert_eq!(fs.read(config).unwrap(), None, "{case}");
        if case == "installed" {
            assert_eq!(fs.read(&hooks.join("pre-commit")).unwrap().as_deref(), Some(USER));
        }
        if chain {
            for name in ["pre-commit", "commit-msg"] {
                assert_eq!(fs.read(&chain_dir.join(name)).unwrap().as_deref(), Some(USER), "{case}: {name}");
            }
        }
        let status = guard_status(&git, &fs).unwrap();
        assert_eq!(status.refs, None, "{case}");
        assert_eq!(status.reference_transaction, HookState::Missing, "{case}");
        assert_eq!(status.pre_push, HookState::Missing, "{case}");
        let again = guard_uninstall(&git, &fs).unwrap();
        assert!(again.removed.is_empty(), "{case}");
        assert_eq!(again.chain, None, "{case}");
        assert_eq!(again.shared, None, "{case}");
    }
}

#[test]
fn guard_uninstall_config_remove_failure_then_retry() {
    let git = GitMemory::new("/repo");
    let fs = Memory::new();
    let config = Path::new("/repo/.git/wuji/guard.json");
    let bytes = b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n";
    fs.write_whole(config, bytes).unwrap();
    fs.fail_once(Method::RemoveFile, io::Error::from(ErrorKind::PermissionDenied));
    assert!(matches!(guard_uninstall(&git, &fs), Err(GuardError::Io { path, error }) if path == config && error.kind() == ErrorKind::PermissionDenied));
    assert_eq!(fs.read(config).unwrap().as_deref(), Some(bytes.as_slice()));
    let removed = guard_uninstall(&git, &fs).unwrap();
    assert!(removed.removed.is_empty());
    assert_eq!(removed.chain, None);
    assert_eq!(removed.shared, None);
    assert_eq!(fs.read(config).unwrap(), None);
}
