// codechi:test zit
use wuji_api::GitRepo;
use wuji_types::{LockName, LockRecord};

use crate::{json, support::{join_wait, raw, release_held_lock, with_store, write, Fixture}};

fn refuse_held_own_branch_lock(case: &str, verb: &str) {
    let f = Fixture::plain();
    let remote = f.root.join("cloud.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", remote.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "cloud", remote.to_str().unwrap()]);
    json::read(f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--checkpoint-remote", "cloud", "--replace"]).output().unwrap(), "init", 0);
    json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", "../checkout", "--parent", "main", "--branch", "feature/x", "--paths", "src"]).output().unwrap(), "folder", 0, "made");
    join_wait(&f.common, 0);
    let checkout = f.root.join("checkout");
    write(&checkout, "src/file", b"checkout work\n");
    let before = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let head = raw(&gitio::Git::new(&checkout), &["rev-parse", "HEAD"]);
    let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "held-by-test".into(), since: 1 };
    let lock = with_store(&f.common, |store| oplog::acquire_lock_in(store, &LockName::Join("feature_x".into()), &holder)).unwrap();
    let args: Vec<&str> = match case {
        "save" => vec!["--json", "save", "checkout work"],
        "save-push" => vec!["--json", "save-push", "checkout work"],
        "join" => vec!["--json", "join"],
        "undo" => vec!["--json", "undo"],
        "resolve" => vec!["--json", "resolve"],
        "folder-drop" => vec!["--json", "--actor", "test", "folder", "remove", checkout.to_str().unwrap(), "--drop"],
        "folder-force" => vec!["--json", "--actor", "test", "folder", "remove", checkout.to_str().unwrap(), "--force"],
        _ => vec!["--json", "--actor", "test", "folder", "remove", checkout.to_str().unwrap()],
    };
    let report = json::check(f.command(&checkout, &args).output().unwrap(), verb, 4, "busy");
    assert!(report.lines().contains("join-feature_x.lock"), "{case}: {report:?}");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), before, "{case}");
    assert_eq!(raw(&gitio::Git::new(&checkout), &["rev-parse", "HEAD"]), head, "{case}");
    assert!(checkout.is_dir(), "{case}");
    release_held_lock(&lock).unwrap();
}

mod checkout_commands_refuse_a_held_own_branch_lock_without_moving_refs {
    #[test]
    fn save() {
        super::refuse_held_own_branch_lock("save", "save");
    }

    #[test]
    fn save_push() {
        super::refuse_held_own_branch_lock("save-push", "save-push");
    }

    #[test]
    fn join() {
        super::refuse_held_own_branch_lock("join", "join");
    }

    #[test]
    fn folder() {
        super::refuse_held_own_branch_lock("folder", "folder");
    }

    #[test]
    fn folder_drop() {
        super::refuse_held_own_branch_lock("folder-drop", "folder");
    }

    #[test]
    fn folder_force() {
        super::refuse_held_own_branch_lock("folder-force", "folder");
    }

    #[test]
    fn undo() {
        super::refuse_held_own_branch_lock("undo", "undo");
    }

    #[test]
    fn resolve() {
        super::refuse_held_own_branch_lock("resolve", "resolve");
    }
}
