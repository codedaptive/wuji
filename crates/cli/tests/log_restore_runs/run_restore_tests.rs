// codechi:test rit
//! run_restore: a full ref name git refuses (refs/heads/req/core/a..b) is oplog's BadMove, exit 3, before any ref is
//! read: no ref is written and the op log gains no record.
//! `ccwuji --json --actor harness-1 restore` runs as a child of the ccwuji binary in a throwaway
//! repository (testkit's TestRepo) with one commit, one done op and the config `ccwuji init` writes first; the setup git
//! and the children run with GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1. The cli lane owns it.
//! restore's usage cases are ZUTs in crates/cli/src/restore/run_restore_tests.rs.

use std::path::Path;
use std::process::{Command, Output, Stdio};

use gitio::Git;
use testkit::{raw_git, RawGitOpts, TestRepo};
use wuji_api::{GitFolder, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{Op, RefMove};

use crate::json::check;
use crate::support::CHILD_ENV;

fn ccwuji(cwd: &Path, args: &[&str]) -> Output {
    let tmp = crate::support::OwnDir::new();
    Command::new(env!("CARGO_BIN_EXE_ccwuji")).current_dir(cwd).env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", cwd).env("USERPROFILE", cwd).env("TMPDIR", &tmp.0)
        .env("TMP", &tmp.0).env("TEMP", &tmp.0).envs(CHILD_ENV)
        .args(args).stdin(Stdio::null()).output().unwrap()
}

macro_rules! zone_folder_follows_restore_case {
    ($name:ident, $obstructed:expr) => {
        #[test]
        fn $name() {
            let f = crate::support::Fixture::new();
            let checkpoint = f.records().into_iter().find(|r| r.phase == wuji_types::OpPhase::Done && r.moves.iter().any(|m| m.refname == crate::support::ZONE)).unwrap().op_id;
            f.write("src/file", b"joined\n");
            f.report(&["--json", "join"], "join", 0, "joined");
            let joined = f.git.read_ref(crate::support::ZONE).unwrap().unwrap();
            let zone_git = Git::new(&f.zone);
            if f.git.index_tree(&f.zone).unwrap() != f.git.commit_info(&joined).unwrap().tree {
                crate::support::raw(&zone_git, &["read-tree", "-m", "-u", f.base.as_str(), joined.as_str()]);
            }
            if $obstructed { std::fs::write(f.zone.join("src/file"), b"local edit\n").unwrap(); }
            let before_index = crate::support::raw(&zone_git, &["ls-files", "--stage"]);
            let output = f.app(&["--json", "--actor", "harness", "restore", &checkpoint, crate::support::ZONE]);
            let r = crate::json::read(output, "restore", 0);
            assert_eq!(f.git.read_ref(crate::support::ZONE).unwrap(), Some(f.base.clone()));
            if $obstructed {
                assert_eq!(std::fs::read(f.zone.join("src/file")).unwrap(), b"local edit\n");
                assert_eq!(crate::support::raw(&zone_git, &["ls-files", "--stage"]), before_index);
                assert!(r.strings("lines").contains(&format!("zone folder {} not moved: local changes are in the way at src/file", f.zone.display())));
                assert_eq!(r.text("owner"), "the zone's coordinator");
                assert_eq!(r.text("next"), format!("move each path listed as in the way out of its zone folder, or put it back to that folder's index copy, and leave the index as it is; then ccwuji folder refresh {} --actor <name>", f.zone.display()));
            } else {
                assert_eq!(std::fs::read(f.zone.join("src/file")).unwrap(), b"base\n");
                assert_eq!(f.git.index_tree(&f.zone).unwrap(), f.git.commit_info(&f.base).unwrap().tree);
                assert!(r.strings("lines").contains(&format!("moved the zone folder {} to its ref's restored value", f.zone.display())));
            }
        }
    };
}
zone_folder_follows_restore_case!(zone_folder_follows_restore_clean, false);
zone_folder_follows_restore_case!(zone_folder_follows_restore_obstructed, true);

#[test]
fn repeat_restore_after_zone_ref_moves_on_leaves_zone_folder() {
    let f = crate::support::Fixture::new();
    let checkpoint = f.records().into_iter().find(|r| r.phase == wuji_types::OpPhase::Done && r.moves.iter().any(|m| m.refname == crate::support::ZONE)).unwrap().op_id;
    f.write("src/file", b"joined\n");
    f.report(&["--json", "join"], "join", 0, "joined");
    let args = ["--json", "--actor", "harness", "--key", "zone-restore-repeat", "restore", &checkpoint, crate::support::ZONE];
    let first = f.report(&args, "restore", 0, "restored");
    let restore_id = f.records().into_iter().find(|r| r.phase == wuji_types::OpPhase::Done && r.key == first.text("key")).unwrap().op_id;
    assert_eq!(f.git.read_ref(crate::support::ZONE).unwrap(), Some(f.base.clone()));
    assert_eq!(std::fs::read(f.zone.join("src/file")).unwrap(), b"base\n");
    f.report(&["--json", "join"], "join", 0, "joined");
    let current = f.git.read_ref(crate::support::ZONE).unwrap().unwrap();
    assert_ne!(current, f.base);
    assert_eq!(std::fs::read(f.zone.join("src/file")).unwrap(), b"joined\n");
    let repeated = f.report(&args, "restore", 0, "already-done");
    assert_eq!(f.git.read_ref(crate::support::ZONE).unwrap(), Some(current));
    assert_eq!(std::fs::read(f.zone.join("src/file")).unwrap(), b"joined\n");
    assert!(repeated.strings("lines").contains(&format!("the folder {} stays: its ref has moved on since op {restore_id}", f.zone.display())), "{:?}", repeated.strings("lines"));
    assert_eq!(repeated.strings("folders_left"), &[f.zone.display().to_string()]);
}

#[test]
fn repeat_restore_after_zone_folder_is_removed_omits_it() {
    let f = crate::support::Fixture::new();
    let checkpoint = f.records().into_iter().find(|r| r.phase == wuji_types::OpPhase::Done && r.moves.iter().any(|m| m.refname == crate::support::ZONE)).unwrap().op_id;
    f.write("src/file", b"joined\n");
    f.report(&["--json", "join"], "join", 0, "joined");
    let args = ["--json", "--actor", "harness", "--key", "zone-restore-repeat", "restore", &checkpoint, crate::support::ZONE];
    f.report(&args, "restore", 0, "restored");
    f.report(&["--json", "join"], "join", 0, "joined");
    assert_ne!(f.git.read_ref(crate::support::ZONE).unwrap(), Some(f.base.clone()));
    // The gone-while-read race is not reached deterministically: git lists a removed worktree as prunable.
    std::fs::remove_dir_all(&f.zone).unwrap();
    let repeated = f.report(&args, "restore", 0, "already-done");
    let path = f.zone.display().to_string();
    assert!(!repeated.strings("lines").iter().any(|line| line.contains(&path)), "{:?}", repeated.strings("lines"));
    assert!(!repeated.strings("folders_left").contains(&path), "{:?}", repeated.strings("folders_left"));
}

#[test]
fn a_ref_name_git_refuses_is_oplogs_bad_move_with_nothing_written() {
    let repo = TestRepo::new().unwrap();
    let git = Git::new(&repo.path);
    std::fs::write(repo.path.join("file"), b"base\n").unwrap();
    raw_git(&repo.path, &["add", "-A"], &RawGitOpts::default());
    raw_git(&repo.path, &["commit", "-qm", "base"], &RawGitOpts::default());
    let base = git.rev_parse("HEAD").unwrap().unwrap();
    let common = git.common_dir().unwrap();
    let init = ccwuji(&repo.path, &[
        "--actor", "harness", "init", "--origin", "main", "--integration", "integration", "--remote", "origin",
        "--floor-bytes", "0",
    ]);
    assert!(init.status.success(), "init: {init:?}");
    crate::support::with_op_log(&git, &common, |log| {
        log.recover().unwrap();
        let op = Op {
            op_id: log.new_op_id(),
            key: "fixture-task".to_string(),
            kind: "fixture".to_string(),
            actor: "fixture".to_string(),
            reason: "a done op to restore to".to_string(),
            at: 1,
            moves: vec![RefMove { refname: "refs/heads/req/core/task".to_string(), old: None, new: base }],
        };
        log.apply(&op).unwrap();
        let before = log.read_op_log().unwrap().records.len();

        let output =
            ccwuji(&repo.path, &["--json", "--actor", "harness-1", "restore", &op.op_id, "refs/heads/req/core/a..b"]);

        let report = check(output, "restore", 3, "refused");
        assert_eq!(
            report.strings("lines")[0],
            "op cannot be applied: ref \"refs/heads/req/core/a..b\" is not a valid ref name (git check-ref-format \
             refused it); fix the op's moves and run again"
        );
        assert_eq!(report.text("next"), "name \"refs/heads/req/core/a..b\" by its full, valid ref name, then repeat");
        assert!(!report.text("next").contains("ccwuji log --ref"), "{}", report.text("next"));
        assert_eq!(git.read_ref("refs/heads/req/core/a..b").unwrap(), None);
        assert_eq!(log.read_op_log().unwrap().records.len(), before);
    });
}
