// codechi:test zit
use wuji_api::GitRepo;
use wuji_types::{LockName, LockRecord};

use crate::{json, support::{join_wait, raw, release_held_lock, with_store, write, Fixture}};

fn checkout(parent: &str) -> Fixture {
    let f = Fixture::plain();
    let remote = f.root.join("cloud.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", remote.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "cloud", remote.to_str().unwrap()]);
    json::read(f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--checkpoint-remote", "cloud", "--replace"]).output().unwrap(), "init", 0);
    if parent == "topic" { raw(&f.git, &["branch", "topic", "main"]); }
    json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", "../checkout", "--parent", parent, "--branch", "feature/x", "--paths", "src"]).output().unwrap(), "folder", 0, "made");
    join_wait(&f.common, 0);
    f
}

fn save_and_edit(f: &Fixture) {
    let path = f.root.join("checkout");
    write(&path, "src/file", b"one\n");
    json::check(f.command(&path, &["--json", "save", "Add file"]).output().unwrap(), "save", 0, "saved");
    write(&path, "src/file", b"one fixed\n");
}

fn non_wuji_refs(f: &Fixture) -> Vec<String> {
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    std::str::from_utf8(&refs).unwrap().lines().filter(|line| !line.starts_with("refs/wuji/")).map(str::to_owned).collect()
}

#[test]
fn checkout_absorb_folds_an_own_commit_into_the_branch() {
    let f = checkout("main");
    save_and_edit(&f);
    let branch = raw(&f.git, &["rev-parse", "refs/heads/feature/x"]);
    let main = raw(&f.git, &["rev-parse", "refs/heads/main"]);
    let report = json::check(f.command(&f.root.join("checkout"), &["--json", "absorb"]).output().unwrap(), "absorb", 0, "absorbed");
    assert!(report.strings("left").is_empty());
    assert_eq!(report.text("next"), "make your change, then ccwuji save");
    assert_ne!(raw(&f.git, &["rev-parse", "refs/heads/feature/x"]), branch);
    assert_eq!(raw(&f.git, &["show", "refs/heads/feature/x:src/file"]), b"one fixed\n");
    assert_eq!(raw(&f.git, &["rev-list", "--count", "main..feature/x"]), b"1\n");
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/main"]), main);
    let report = json::check(f.command(&f.root.join("checkout"), &["--json", "absorb"]).output().unwrap(), "absorb", 0, "nothing-to-absorb");
    assert_eq!(report.text("next"), "make your change, then ccwuji save");
}

#[test]
fn checkout_absorb_refusals_move_nothing() {
    let mut failed = Vec::new();
    for (case, parent, exit, outcome, line) in [
        ("held-own-lock", "main", 4, "busy", "join-feature_x.lock"),
        ("held-parent-lock", "main", 4, "busy", "join-main.lock"),
        ("parent-missing", "topic", 3, "refused", "topic does not exist"),
        ("branch-missing", "main", 3, "refused", "the branch feature/x does not exist, so absorb rewrites nothing; nothing moved"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let f = checkout(parent);
            save_and_edit(&f);
            if case == "parent-missing" { raw(&f.git, &["update-ref", "-d", "refs/heads/topic"]); }
            if case == "branch-missing" { raw(&f.git, &["update-ref", "-d", "refs/heads/feature/x"]); }
            let lock_key = match case {
                "held-own-lock" => Some("feature_x"),
                "held-parent-lock" => Some("main"),
                _ => None,
            };
            let lock = lock_key.map(|key| {
                let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "held-by-test".into(), since: 1 };
                with_store(&f.common, |store| oplog::acquire_lock_in(store, &LockName::Join(key.into()), &holder)).unwrap()
            });
            let before = non_wuji_refs(&f);
            let output = f.command(&f.root.join("checkout"), &["--json", "absorb"]).output().unwrap();
            if let Some(lock) = lock { release_held_lock(&lock).unwrap(); }
            let report = json::check(output, "absorb", exit, outcome);
            assert!(report.lines().contains(line), "{case}: {report:?}");
            assert!(!report.lines().contains("zone") && !report.lines().contains("request"), "{case}: {report:?}");
            assert_eq!(non_wuji_refs(&f), before, "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
