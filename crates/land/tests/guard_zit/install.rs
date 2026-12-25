// codechi:test zit
use git_memory::GitMemory;
use land::guard_install_chained;
use std::path::Path;
use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{GuardError, LandRefs};

const NAMES: [&str; 2] = ["reference-transaction", "pre-push"];
const OLD: [&[u8]; 2] = [
    b"#!/bin/sh\nexec mortar guard-hook reference-transaction \"$@\"\n",
    b"#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\n",
];
const NEW: [&[u8]; 2] = [
    b"#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n",
    b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n",
];
const USER: &[u8] = b"#!/bin/sh\necho user\n";

#[test]
fn guard_install_old_and_foreign_hooks() {
    for foreign in [None, Some(0), Some(1)] {
        let git = GitMemory::new("/repo");
        let fs = Memory::new();
        let hooks = Path::new("/repo/.git/hooks");
        let config = Path::new("/repo/.git/wuji/guard.json");
        for (index, old) in OLD.iter().enumerate() {
            fs.write_whole(&hooks.join(NAMES[index]), if foreign == Some(index) { USER } else { old }).unwrap();
        }
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let result = guard_install_chained(&git, &fs, &refs, None, &[]);
        match foreign {
            None => {
                result.unwrap();
                assert_eq!(fs.read(config).unwrap().as_deref(), Some(b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n".as_slice()));
                for (index, expected) in NEW.iter().enumerate() {
                    let path = hooks.join(NAMES[index]);
                    assert_eq!(fs.read(&path).unwrap().as_deref(), Some(*expected));
                    assert!(fs.runnable(&path));
                }
            }
            Some(index) => {
                assert!(matches!(result, Err(GuardError::ForeignHook { path }) if path == hooks.join(NAMES[index])));
                for (i, old) in OLD.iter().enumerate() {
                    assert_eq!(fs.read(&hooks.join(NAMES[i])).unwrap().as_deref(), Some(if i == index { USER } else { old }));
                }
                assert_eq!(fs.read(config).unwrap(), None);
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn guard_install_rewrites_nonrunnable_hook_with_same_bytes() {
    let git = GitMemory::new("/repo");
    let fs = Memory::new();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let hook = Path::new("/repo/.git/hooks/pre-push");
    fs.write_whole(hook, NEW[1]).unwrap();
    assert!(!fs.runnable(hook));
    guard_install_chained(&git, &fs, &refs, None, &[]).unwrap();
    assert_eq!(fs.read(hook).unwrap().as_deref(), Some(NEW[1]));
    assert!(fs.runnable(hook));
    guard_install_chained(&git, &fs, &refs, None, &[]).unwrap();
    assert_eq!(fs.read(hook).unwrap().as_deref(), Some(NEW[1]));
    assert!(fs.runnable(hook));
}
