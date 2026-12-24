// codechi:test zit
use git_memory::GitMemory;
use land::rewrite_old_guard_hooks;
use std::path::Path;
use system_memory::Memory;
use wuji_api::FileSystem;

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

type Case<'a> = (&'a str, [Option<&'a [u8]>; 2], [Option<&'a [u8]>; 2], &'a [usize]);

#[test]
fn rewrite_old_guard_hooks_cases() {
    let edited = b"#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\nX";
    let cases: &[Case] = &[
        ("both old", [Some(OLD[0]), Some(OLD[1])], [Some(NEW[0]), Some(NEW[1])], &[0, 1]),
        ("old and user", [Some(OLD[0]), Some(USER)], [Some(NEW[0]), Some(USER)], &[0]),
        ("user and old", [Some(USER), Some(OLD[1])], [Some(USER), Some(NEW[1])], &[1]),
        ("edited old", [None, Some(edited)], [None, Some(edited)], &[]),
        ("missing", [None, None], [None, None], &[]),
        ("already new", [Some(NEW[0]), Some(NEW[1])], [Some(NEW[0]), Some(NEW[1])], &[]),
    ];
    for (case, before, after, rewritten) in cases {
        let git = GitMemory::new("/repo");
        let fs = Memory::new();
        let hooks = Path::new("/repo/.git/hooks");
        for (index, bytes) in before.iter().enumerate() {
            if let Some(bytes) = bytes {
                fs.write_whole(&hooks.join(NAMES[index]), bytes).unwrap();
            }
        }
        let paths: Vec<_> = rewritten.iter().map(|index| hooks.join(NAMES[*index])).collect();
        assert_eq!(rewrite_old_guard_hooks(&git, &fs).unwrap(), paths, "{case}");
        for (index, expected) in after.iter().enumerate() {
            assert_eq!(fs.read(&hooks.join(NAMES[index])).unwrap().as_deref(), *expected, "{case}, hook {index}");
        }
        for index in *rewritten {
            assert!(fs.runnable(&hooks.join(NAMES[*index])), "{case}");
        }
        assert!(rewrite_old_guard_hooks(&git, &fs).unwrap().is_empty(), "{case}: repeat");
        for (index, expected) in after.iter().enumerate() {
            assert_eq!(fs.read(&hooks.join(NAMES[index])).unwrap().as_deref(), *expected, "{case}: repeat hook {index}");
        }
        assert_eq!(fs.read(Path::new("/repo/.git/wuji/guard.json")).unwrap(), None, "{case}");
    }
}
