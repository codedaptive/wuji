// codechi:test rit
//! Chained guard hooks in a bare repository through the built binary and real Git.
use crate::{hook_bin::hook_bin, refs::refs, support::{raw, script, Fixture, CHILD_ENV}};
use gitio::Git;
use std::{fs, path::{Path, PathBuf}, process::Command};
use testkit::{path_with_first, real_git};
use wuji_api::{GitRefs, GitRepo};
use wuji_system::System;

fn bare() -> (Fixture, Git, PathBuf) {
    let f = Fixture::new();
    let path = f.root.join("bare.git");
    raw(&f.git, &["init", "--bare", path.to_str().unwrap()]);
    raw(&f.git, &["push", path.to_str().unwrap(), &format!("{}:refs/heads/main", f.base)]);
    let git = Git::new(&path);
    land::guard_install_chained(&git, &System, &refs(), None, &[]).unwrap();
    let bin = hook_bin(&f.root);
    (f, git, bin)
}

fn set_chain(bare: &Path, chain: &str) {
    let config = bare.join("wuji/guard.json");
    let text = fs::read_to_string(&config).unwrap();
    assert_eq!(text, "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n");
    let mut value = String::new();
    wuji_types::write_json_string(&mut value, chain);
    fs::write(config, format!("{},\"chain\":{value}}}\n", text.trim_end().strip_suffix('}').unwrap())).unwrap();
}

fn update(f: &Fixture, git: &Git, bin: &Path) -> std::process::Output {
    Command::new(real_git()).current_dir(git.repo())
        .args(["update-ref", "refs/heads/free", f.base.as_str()])
        .env_clear().envs(CHILD_ENV).env("PATH", path_with_first(bin))
        .env("HOME", &f.root).env("USERPROFILE", &f.root).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0).output().unwrap()
}

#[test]
fn relative_chain_allows_real_bare_ref_update() {
    let (f, git, bin) = bare();
    set_chain(git.repo(), "own-hooks");
    let output = update(&f, &git, &bin);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(git.read_ref("refs/heads/free").unwrap(), Some(f.base.clone()));
}

#[test]
fn relative_chain_runs_from_bare_git_dir() {
    let (f, git, bin) = bare();
    let chain = git.repo().join("own-hooks");
    fs::create_dir(&chain).unwrap();
    script(&chain.join("reference-transaction"), b"#!/bin/sh\nprintf ran > marker\n");
    set_chain(git.repo(), "own-hooks");
    let output = update(&f, &git, &bin);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(fs::read(git.repo().join("marker")).unwrap(), b"ran");
    assert_eq!(git.read_ref("refs/heads/free").unwrap(), Some(f.base.clone()));
}

#[test]
fn relative_chain_in_bare_linked_admin_reports_toplevel_failure() {
    let (f, git, bin) = bare();
    let linked = f.root.join("linked");
    raw(&git, &["-c", &format!("core.hooksPath={}", f.root.join("no-hooks").display()),
        "worktree", "add", "--detach", linked.to_str().unwrap(), f.base.as_str()]);
    let admin = git.repo().join("worktrees/linked");
    for base in [git.repo(), admin.as_path()] {
        let chain = base.join("own-hooks");
        fs::create_dir(&chain).unwrap();
        script(&chain.join("post-commit"), b"#!/bin/sh\nprintf ran > marker\n");
    }
    set_chain(git.repo(), "own-hooks");
    let output = Command::new(env!("CARGO_BIN_EXE_ccwuji")).current_dir(&admin)
        .args(["guard-hook", "post-commit"]).env_clear().envs(CHILD_ENV).env("PATH", path_with_first(&bin))
        .env("HOME", &f.root).env("USERPROFILE", &f.root).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0).output().unwrap();
    assert_eq!(output.status.code(), Some(5), "{output:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(text.contains("this operation must be run in a work tree"), "{output:?}");
    assert!(!text.contains("could not read the worktree top"), "{output:?}");
    assert!(!admin.join("marker").exists());
    assert!(!git.repo().join("marker").exists());
}

#[test]
fn absolute_chain_runs_on_bare_ref_update() {
    let (f, git, bin) = bare();
    let chain = f.root.join("own-hooks");
    fs::create_dir(&chain).unwrap();
    script(&chain.join("reference-transaction"), b"#!/bin/sh\nprintf ran > marker\n");
    set_chain(git.repo(), chain.to_str().unwrap());
    let output = update(&f, &git, &bin);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(fs::read(git.repo().join("marker")).unwrap(), b"ran");
    assert_eq!(git.read_ref("refs/heads/free").unwrap(), Some(f.base.clone()));
}
