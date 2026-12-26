// codechi:test rit
use std::{fs, path::Path};
use crate::json;
use super::uninit::{initialized, run};
use testkit::{raw_git, RawGitOpts};
use wuji_api::GitRepo;

#[test]
fn foreign_hook_beside_guard_stays() {
    let f = initialized();
    let hook = f.common.join("hooks/post-merge");
    fs::write(&hook, b"#!/bin/sh\nexit 0\n").unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert_eq!(fs::read(hook).unwrap(), b"#!/bin/sh\nexit 0\n");
    for name in ["pre-push", "reference-transaction"] { assert!(!f.common.join("hooks").join(name).exists()); }
}

#[cfg(unix)]
#[test]
fn chained_guard_hooks_are_removed_and_chain_named() {
    use std::os::unix::fs::PermissionsExt;
    let f = initialized();
    let chain = f.git.repo().join("own-hooks");
    fs::create_dir(&chain).unwrap();
    let own = chain.join("post-merge");
    fs::write(&own, b"#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&own, fs::Permissions::from_mode(0o755)).unwrap();
    run(&f, f.git.repo(), &["guard", "install", "--chain", chain.to_str().unwrap()], "guard", 0, "installed");
    for name in ["pre-push", "reference-transaction", "post-merge"] { assert!(f.common.join("hooks").join(name).exists()); }
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(report.lines().contains(chain.to_str().unwrap()));
    for name in ["pre-push", "reference-transaction", "post-merge"] { assert!(!f.common.join("hooks").join(name).exists()); }
    assert_eq!(fs::read(own).unwrap(), b"#!/bin/sh\nexit 0\n");
}

#[test]
fn global_hooks_path_keeps_shared_hooks() {
    let f = initialized();
    let home = f.root.join("home");
    let hooks = home.join("shared-hooks");
    fs::create_dir_all(&hooks).unwrap();
    let global = home.join("gitconfig");
    raw_git(&home, &["config", "--file", global.to_str().unwrap(), "core.hooksPath", hooks.to_str().unwrap()], &RawGitOpts::default());
    let names = ["pre-push", "reference-transaction"];
    for name in names { fs::copy(f.common.join("hooks").join(name), hooks.join(name)).unwrap(); }
    let before = names.map(|name| fs::read(hooks.join(name)).unwrap());
    let bin = Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap();
    let path = std::env::join_paths(std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let output = f.command(f.git.repo(), &["--json", "--actor", "test", "uninit"])
        .env("PATH", &path).env("HOME", &home).env("USERPROFILE", &home).env("GIT_CONFIG_GLOBAL", &global).output().unwrap();
    let report = json::check(output, "uninit", 0, "removed");
    assert!(report.lines().contains(hooks.to_str().unwrap()));
    assert!(report.lines().contains("only once no other guarded repository uses them"));
    assert_eq!(names.map(|name| fs::read(hooks.join(name)).unwrap()), before);
    assert!(!f.common.join("wuji").exists());
    let update = std::process::Command::new("git")
        .current_dir(f.git.repo())
        .env("PATH", path)
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .env("GIT_CONFIG_GLOBAL", &global)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["update-ref", "refs/heads/after-uninit", "HEAD"])
        .output().unwrap();
    assert!(!update.status.success(), "{update:?}");
    assert!(String::from_utf8_lossy(&update.stderr).contains("guard.json"), "{update:?}");
}
