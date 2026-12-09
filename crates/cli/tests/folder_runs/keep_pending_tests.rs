#![cfg(unix)]

use std::{fs, os::unix::process::ExitStatusExt, process::Output};
use testkit::{path_with_first, raw_git, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint, RawGitOpts};
use crate::{json, run_folder_keep_tests::{command, Fixture}};

const REQUEST: &str = "refs/heads/req/core/task";

fn app(fx: &Fixture, args: &[&str]) -> Output {
    command(&fx.repo.path, &fx.tmp.0, &fx.request).args(args).output().unwrap()
}

fn killed_keep(with_undo_step: bool) -> Fixture {
    let mut fx = Fixture::new();
    if with_undo_step {
        fs::write(fx.request.join("Cargo.toml"), b"[workspace]\n# request work\n").unwrap();
        let saved = app(&fx, &["save", "Save request work"]);
        assert_eq!(saved.status.code(), Some(0), "{saved:?}");
        fx.request_tip = fx.git.read_ref(REQUEST).unwrap().unwrap();
        for k in 1..=2 {
            let folder = fx.try_folder(k);
            raw_git(&folder, &["rebase", fx.request_tip.as_str()], &RawGitOpts::default());
            let saved = command(&fx.repo.path, &fx.tmp.0, &folder).args(["save", "Save rebased attempt"]).output().unwrap();
            assert_eq!(saved.status.code(), Some(0), "{saved:?}");
            fx.tips[k - 1] = fx.git.read_ref(&format!("refs/heads/try/core/task/{k}")).unwrap().unwrap();
        }
    }
    let shimbin = fx.repo.path.join("shimbin");
    fs::create_dir(&shimbin).unwrap();
    write_git_path_kill_shim(&shimbin, 1, KillPoint::After).unwrap();
    let mut worker = test_child("run_folder_keep_tests::keep_worker").unwrap();
    worker.env("WUJI_TEST_ROOT", &fx.repo.path).env("WUJI_TEST_TMP", &fx.tmp.0)
        .env("WUJI_TEST_REQUEST", &fx.request).env("WUJI_TEST_PATH", path_with_first(&shimbin));
    let killed = run_with_kill_gate(&mut worker, &fx.repo.path).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.tips[1].clone()));
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"a\n");
    fx
}

fn assert_finished(fx: &Fixture) {
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"two\n", "keep's folder move was not finished");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.tips[1].clone()), "request branch moved off kept tip");
    let opts = RawGitOpts::default();
    let index = raw_git(&fx.request, &["write-tree"], &opts).stdout;
    let tree = raw_git(&fx.request, &["rev-parse", &format!("{}^{{tree}}", fx.tips[1])], &opts).stdout;
    assert_eq!(index, tree, "index does not match kept tip");
}

#[test]
fn keep_pending_status_reports_stalled_move() {
    let fx = killed_keep(false);
    let report = json::read(app(&fx, &["--json", "status"]), "status", 0);
    assert_eq!(report.text("outcome"), "stalled");
    assert_eq!(report.text("next"), "ccwuji save \"<sentence>\"");
    assert_eq!(report.text("stalled_from"), fx.request_tip.as_str());
    assert_eq!(report.text("stalled_to"), fx.tips[1].as_str());
    assert!(report.lines().lines().any(|line| line == format!("folder keep 2's folder move is stalled: {REQUEST} stands at {}, the folder at {}", fx.tips[1], fx.request_tip)));
}

#[test]
fn keep_pending_save_finishes_move_without_a_commit() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "save", "Save the work"]);
    assert_finished(&fx);
    let report = json::check(output, "save", 0, "unchanged");
    assert!(!report.flag("written"));
    assert_eq!(report.text("finished_move_from"), fx.request_tip.as_str());
    assert_eq!(report.text("finished_move_to"), fx.tips[1].as_str());
    assert!(report.lines().lines().any(|line| line == format!("the folder stands at folder keep 2's tip: {} -> {}", fx.request_tip, fx.tips[1])));
}

#[test]
fn keep_pending_join_finishes_move_before_joining() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "join"]);
    assert_finished(&fx);
    json::check(output, "join", 0, "joined");
}

#[test]
fn keep_pending_absorb_finishes_move() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "absorb"]);
    assert_finished(&fx);
    json::check(output, "absorb", 0, "nothing-to-absorb");
}

#[test]
fn keep_pending_undo_finishes_move_before_refusing_foreign_move() {
    let fx = killed_keep(true);
    let output = app(&fx, &["--json", "undo"]);
    assert_finished(&fx);
    json::read(output, "undo", 3);
}

#[test]
fn keep_pending_resolve_finishes_move() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "resolve"]);
    assert_finished(&fx);
    let report = json::read(output, "resolve", 0);
    assert!(report.lines().contains("nothing to resolve"));
}

#[test]
fn keep_pending_release_finishes_move() {
    let fx = killed_keep(false);
    let output = app(&fx, &["--json", "--actor", "harness", "folder", "release", fx.request.to_str().unwrap()]);
    assert_finished(&fx);
    json::check(output, "folder", 0, "not-on-partners");
}
