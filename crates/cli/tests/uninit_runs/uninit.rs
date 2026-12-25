// codechi:test rit
use std::{fs, path::Path};
use crate::{json, support::{raw, Fixture}};
use wuji_api::GitRepo;

pub(super) fn command(f: &Fixture, cwd: &Path, args: &[&str]) -> std::process::Output {
    let binary = Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap();
    let path = std::env::join_paths(std::iter::once(binary.to_path_buf()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    f.command(cwd, args).env("PATH", path).output().unwrap()
}

pub(super) fn run(f: &Fixture, cwd: &Path, words: &[&str], verb: &str, exit: i32, outcome: &str) -> json::Report {
    let mut args = vec!["--json"];
    if !matches!(words.first(), Some(&"save" | &"join")) {
        args.extend_from_slice(&["--actor", "test"]);
    }
    args.extend_from_slice(words);
    json::check(command(f, cwd, &args), verb, exit, outcome)
}

pub(super) fn initialized() -> Fixture {
    let f = Fixture::new();
    let bare = f.root.join("origin.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", bare.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "origin", bare.to_str().unwrap()]);
    raw(&f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
    raw(&f.git, &["branch", "integration", "main"]);
    raw(&f.git, &["checkout", "-q", "--detach"]);
    json::read(command(&f, f.git.repo(), &["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--require-none", "--floor-bytes", "0", "--replace"]), "init", 0);
    run(&f, f.git.repo(), &["guard", "install"], "guard", 0, "installed");
    f
}

#[test]
fn uninit_removes_clean_state_and_repeat_is_nothing() {
    let f = initialized();
    f.write("src/file", b"joined work\n");
    run(&f, &f.request, &["save", "Save work"], "save", 0, "saved");
    run(&f, &f.request, &["join"], "join", 0, "joined");
    let squash = run(&f, f.git.repo(), &["squash", "core"], "squash", 0, "squashed");
    run(&f, f.git.repo(), &["land", squash.text("commit")], "land", 0, "landed");
    run(&f, f.git.repo(), &["publish"], "publish", 0, "published");
    let after = command(&f, f.git.repo(), &["--json", "--actor", "test", "after-publish", "core"]);
    json::read(after, "after-publish", 0);
    let main = raw(&f.git, &["rev-parse", "refs/heads/main"]);
    let integration = raw(&f.git, &["rev-parse", "refs/heads/integration"]);
    let remote = raw(&f.git, &["ls-remote", "origin"]);
    json::check(f.command(f.git.repo(), &["--json", "uninit", "--actor", "test"]).output().unwrap(), "uninit", 0, "removed");
    assert!(!f.common.join("wuji").exists());
    assert!(!f.request.exists());
    assert!(!f.zone.exists());
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/zone/", "refs/heads/req/", "refs/heads/try/", "refs/wuji/"]), b"");
    let worktrees = raw(&f.git, &["worktree", "list", "--porcelain"]);
    assert!(!String::from_utf8_lossy(&worktrees).contains(f.request.to_str().unwrap()));
    assert!(!String::from_utf8_lossy(&worktrees).contains(f.zone.to_str().unwrap()));
    for hook in ["reference-transaction", "pre-push"] { assert!(!f.common.join("hooks").join(hook).exists()); }
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/main"]), main);
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/integration"]), integration);
    assert_eq!(raw(&f.git, &["ls-remote", "origin"]), remote);
    json::check(f.command(f.git.repo(), &["--json", "uninit", "--actor", "test"]).output().unwrap(), "uninit", 0, "nothing");
}

#[test]
fn unsaved_request_refuses_without_changes() {
    let f = initialized();
    f.write("src/file", b"unsaved\n");
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let worktrees = raw(&f.git, &["worktree", "list", "--porcelain"]);
    let hooks = ["reference-transaction", "pre-push"].map(|name| fs::read(f.common.join("hooks").join(name)).unwrap());
    let report = json::check(f.command(f.git.repo(), &["--json", "uninit", "--actor", "test"]).output().unwrap(), "uninit", 3, "work-left");
    assert!(report.lines().contains(&format!("{} has work that is not saved", f.request.display())));
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(raw(&f.git, &["worktree", "list", "--porcelain"]), worktrees);
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"unsaved\n");
    assert!(f.zone.exists());
    assert!(f.common.join("wuji/config.json").exists());
    assert_eq!(["reference-transaction", "pre-push"].map(|name| fs::read(f.common.join("hooks").join(name)).unwrap()), hooks);
}
