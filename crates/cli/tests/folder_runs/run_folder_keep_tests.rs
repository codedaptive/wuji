// codechi:test rit
use std::fs;
use std::process::Output;

use crate::keep_fixture::{ops, text, Fixture, ACTOR, TRY_PREFIX};
use crate::support::with_store;
use testkit::{raw_git, RawGitOpts};
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_types::{Oid, OpRecord, TRYSNAP_REF_PREFIX};
#[cfg(unix)]
use {
    crate::keep_fixture::REQUEST,
    std::os::unix::process::ExitStatusExt,
    testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint},
};

fn member(output: &Output, key: &str) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let tag = format!("\"{key}\":\"");
    let at = stdout.find(&tag).unwrap_or_else(|| panic!("no {key} in: {stdout}")) + tag.len();
    wuji_types::parse_json_string(&stdout, at).unwrap().0
}

/// A harness verb's next step is never aimed at an agent: it names no agent verb and asks no agent to
/// run anything.
fn assert_harness_next(next: &str) {
    for agent_verb in ["ccwuji save", "ccwuji join", "ccwuji need", "ccwuji resolve", "ccwuji status"] {
        assert!(!next.contains(agent_verb), "next names an agent verb: {next}");
    }
    assert!(!next.contains("agent run"), "next is aimed at an agent: {next}");
}

/// Every op of the verb names the --actor. A stale-lock takeover is oplog's own record of taking the lock, with the
/// taker's pid@host as its actor (oplog takeover_op), not an op of the verb, so it is left out.
fn assert_ops_by_actor(records: &[OpRecord], out: &str) {
    for record in records.iter().filter(|r| r.kind != "lock-takeover") {
        assert_eq!(record.actor, ACTOR, "op {} ({}) logged by another actor: {out}", record.op_id, record.kind);
    }
}

fn assert_folderless_keep_recorded(fx: &Fixture) {
    let records = with_store(&fx.common, oplog::read_valued_log_in).unwrap().records;
    let done: Vec<_> = records.iter().filter(|r|
        r.record.kind == "folder-keep" && r.record.phase == wuji_types::OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    assert!(done[0].record.moves.contains(&wuji_types::RefMove {
        refname: "refs/heads/try/core/task/3".into(), old: Some(fx.request_tip.clone()),
        new: Oid::parse(&"0".repeat(fx.request_tip.as_str().len())).unwrap(),
    }));
}

#[test]
fn keep_of_a_saved_attempt_moves_the_request_to_it_and_removes_the_attempts() {
    let fx = Fixture::new();
    let before = ops(&fx.common).len();
    let kept = fx.keep(2);
    let out = text(&kept);
    assert_eq!(kept.status.code(), Some(0), "{out}");
    assert_eq!(member(&kept, "outcome"), "kept", "{out}");
    assert_harness_next(&member(&kept, "next"));
    fx.assert_kept_two(&out);
    let all = ops(&fx.common);
    let logged = &all[before..];
    assert!(logged.iter().any(|r| r.kind == "folder-keep"), "no folder-keep op: {logged:?}\n{out}");
    assert_ops_by_actor(logged, &out);
}

#[test]
fn keep_over_a_folderless_attempt_with_no_snapshot_goes_ahead() {
    let fx = Fixture::new();
    fx.branch_only_attempt(3);
    let kept = fx.keep(2);
    let out = text(&kept);
    assert_eq!(kept.status.code(), Some(0), "{out}");
    assert_eq!(member(&kept, "outcome"), "kept", "{out}");
    assert_harness_next(&member(&kept, "next"));
    fx.assert_kept_two(&out);
    assert_folderless_keep_recorded(&fx);
    assert_eq!(fx.git.read_ref(&format!("{TRYSNAP_REF_PREFIX}core/task/3")).unwrap(), None, "{out}");
}

#[test]
fn keep_over_a_folderless_attempt_with_a_different_snapshot_tree_keeps_its_snapshot() {
    let fx = Fixture::new();
    fx.branch_only_attempt(3);
    let made = raw_git(fx.git.repo(), &["hash-object", "-t", "tree", "-w", "--stdin"],
        &RawGitOpts { stdin: Some(Vec::new()), ..RawGitOpts::default() });
    let tree = String::from_utf8(made.stdout).unwrap().trim().to_string();
    assert_ne!(tree, fx.git.commit_info(&fx.request_tip).unwrap().tree.as_str());
    let made = raw_git(fx.git.repo(), &["commit-tree", &tree, "-p", fx.request_tip.as_str(), "-m", "snapshot"],
        &RawGitOpts::default());
    let trysnap = String::from_utf8(made.stdout).unwrap().trim().to_string();
    let trysnap_ref = format!("{TRYSNAP_REF_PREFIX}core/task/3");
    raw_git(fx.git.repo(), &["update-ref", &trysnap_ref, &trysnap], &RawGitOpts::default());
    let kept = fx.keep(2);
    let out = text(&kept);
    assert_eq!(kept.status.code(), Some(0), "{out}");
    assert_eq!(member(&kept, "outcome"), "kept", "{out}");
    assert_harness_next(&member(&kept, "next"));
    fx.assert_kept_two(&out);
    assert_folderless_keep_recorded(&fx);
    let snapshot = fx.git.read_ref(&trysnap_ref).unwrap().map(|oid| oid.as_str().to_string());
    assert_eq!(snapshot, Some(trysnap), "{out}");
}

#[test]
fn an_unsaved_attempt_is_refused_and_nothing_changes() {
    let fx = Fixture::new();
    fs::write(fx.try_folder(1).join("src/a/a.txt"), b"one, unsaved\n").unwrap();
    let before = ops(&fx.common).len();
    let refused = fx.keep(2);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    let next = member(&refused, "next");
    assert_eq!(next, "repeat once each listed attempt's work is saved", "{out}");
    assert_harness_next(&next);
    fx.assert_nothing_changed(before, &out);
    assert_eq!(fs::read(fx.try_folder(1).join("src/a/a.txt")).unwrap(), b"one, unsaved\n", "{out}");
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"a\n", "{out}");
}

#[test]
fn a_request_folder_with_unsaved_work_is_refused_and_nothing_runs() {
    let fx = Fixture::new();
    fs::write(fx.request.join("src/a/a.txt"), b"request, unsaved\n").unwrap();
    let before = ops(&fx.common).len();
    let refused = fx.keep(2);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    let next = member(&refused, "next");
    assert_eq!(next, "repeat once the request folder's work is saved", "{out}");
    assert_harness_next(&next);
    fx.assert_nothing_changed(before, &out);
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"request, unsaved\n", "{out}");
}

#[cfg(unix)]
#[test]
fn run_folder_keep_answers_an_unreachable_orphan_attempt_folder() {
    use std::os::unix::fs::PermissionsExt;

    let fx = Fixture::new();
    let folder = fs::canonicalize(fx.try_folder(1)).unwrap();
    let parent = folder.parent().unwrap();
    raw_git(fx.git.repo(), &["update-ref", "-d", &format!("{TRY_PREFIX}1")], &RawGitOpts::default());
    let refs = raw_git(fx.git.repo(), &["for-each-ref", "--format=%(refname) %(objectname)"], &RawGitOpts::default()).stdout;
    let permissions = fs::metadata(parent).unwrap().permissions();
    fs::set_permissions(parent, fs::Permissions::from_mode(0o000)).unwrap();
    let inaccessible = fs::metadata(&folder).err().map(|e| e.kind());
    let output = crate::keep_fixture::command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .args(["--actor", ACTOR, "--json", "folder", "keep", "2"]).output();
    fs::set_permissions(parent, permissions).unwrap();
    assert_eq!(inaccessible, Some(std::io::ErrorKind::PermissionDenied));
    let report = crate::json::check(output.unwrap(), "folder", 3, "refused");
    let prefix = format!("{} cannot be reached: ", folder.display());
    assert!(report.strings("lines").iter().any(|line| line.strip_prefix(&prefix).is_some_and(|why| !why.is_empty())));
    assert!(report.strings("lines").iter().any(|line| line == "nothing changed"));
    assert_eq!(report.text("next"), format!("reach the volume it was on, then repeat; if it was deleted from a volume that came back under another identity, unlock and prune it by hand (git worktree unlock {}, git worktree prune) and the next ccwuji sweep --actor <name> deletes its joined branch", folder.display()));
    assert!(folder.exists());
    assert_eq!(raw_git(fx.git.repo(), &["for-each-ref", "--format=%(refname) %(objectname)"], &RawGitOpts::default()).stdout, refs);
}

#[test]
fn keep_remake_busy_reports_remade_before_nothing_set_aside() {
    let fx = Fixture::new();
    for k in 1..=2 {
        raw_git(fx.git.repo(), &["update-ref", "-d", &format!("{TRY_PREFIX}{k}")], &RawGitOpts::default());
    }
    let admin = fx.git.git_dir(&fx.try_folder(2)).unwrap();
    let id = admin.file_name().unwrap().to_str().unwrap();
    let holder = wuji_types::LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "test-held".into(), since: 1 };
    let lock = with_store(&fx.common, |store| {
        oplog::acquire_lock_in(store, &wuji_types::LockName::Folder(id.into()), &holder)
    }).unwrap();
    let out = crate::keep_fixture::command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .env("WUJI_FOLDERS_WAIT_SECS", "0").args(["--actor", ACTOR, "--json", "folder", "keep", "2"]).output().unwrap();
    oplog::release_lock_in(oplog_files::Files::of_lock(&lock.path).store(), &lock).unwrap();
    let report = crate::json::check(out, "folder", 4, "busy");
    let lines = report.strings("lines");
    assert_eq!(lines.first().unwrap(), &format!("re-made the orphan attempt folder {}", fx.try_folder(1).display()));
    assert!(lines.last().unwrap().ends_with("; nothing set aside"), "{lines:?}");
}

#[test]
fn an_orphan_attempt_is_remade_and_the_keep_of_another_finishes_in_one_command() {
    let fx = Fixture::new();
    // Attempt 1 loses its try branch; its folder and trysnap ref stay, so it is an orphan remake_orphans can re-make.
    let try_one = format!("{TRY_PREFIX}1");
    raw_git(fx.git.repo(), &["update-ref", "-d", try_one.as_str()], &RawGitOpts::default());
    let before = ops(&fx.common).len();
    let kept = fx.keep(2);
    let out = text(&kept);
    assert_eq!(kept.status.code(), Some(0), "{out}");
    assert_eq!(member(&kept, "outcome"), "kept", "{out}");
    assert_harness_next(&member(&kept, "next"));
    fx.assert_kept_two(&out);
    let all = ops(&fx.common);
    let logged = &all[before..];
    assert!(
        logged.iter().any(|r| r.kind == "folder-branch" && r.moves.iter().any(|m| m.refname == try_one)),
        "no folder-branch op re-made try 1: {logged:?}\n{out}"
    );
    assert!(logged.iter().any(|r| r.kind == "folder-keep"), "no folder-keep op: {logged:?}\n{out}");
    assert_ops_by_actor(logged, &out);
}

#[cfg(unix)]
#[test]
fn a_keep_killed_between_its_op_and_the_folder_move_is_finished_by_a_plain_repeat() {
    let fx = Fixture::new();
    let shimbin = fx.repo.path.join("shimbin");
    fs::create_dir(&shimbin).unwrap();
    write_git_path_kill_shim(&shimbin, 1, KillPoint::After).unwrap();
    let before = ops(&fx.common).len();
    let mut worker = test_child("keep_fixture::keep_worker").unwrap();
    worker.env("WUJI_TEST_ROOT", &fx.repo.path).env("WUJI_TEST_TMP", &fx.tmp.0)
        .env("WUJI_TEST_REQUEST", &fx.request)
        .env("WUJI_TEST_PATH", path_with_first(&shimbin));
    let killed = run_with_kill_gate(&mut worker, &fx.repo.path).unwrap();
    let out = text(&killed);
    assert_eq!(killed.status.signal(), Some(9), "worker: {killed:?}");
    // keep's op ran: the request branch is at try 2's tip and the attempts are gone; the request folder did not move.
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.tips[1].clone()), "{out}");
    assert!(fx.git.list_refs(TRY_PREFIX).unwrap().is_empty(), "{out}");
    assert!(!fx.try_folder(2).exists(), "{out}");
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"a\n", "{out}");

    let repeated = fx.keep(2);
    let out = text(&repeated);
    assert_eq!(repeated.status.code(), Some(0), "repeat: {out}");
    assert_eq!(member(&repeated, "outcome"), "already-done", "repeat: {out}");
    assert_harness_next(&member(&repeated, "next"));
    fx.assert_kept_two(&out);
    let all = ops(&fx.common);
    assert_ops_by_actor(&all[before..], &out);
}
