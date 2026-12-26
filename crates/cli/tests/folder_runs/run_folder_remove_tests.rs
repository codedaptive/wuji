// codechi:test rit
//! `ccwuji folder remove`: a joined, saved request folder removed with its branch and snapshot ref, presence present;
//! one deleted by hand removed as gone; one under a parent that refuses reading refused as unreachable, nothing
//! changed; unsaved work, remaining attempts, a zone folder and an attempt folder with an unborn HEAD each refused
//! with nothing removed. A joined request that never saved, and one with a snapshot older than its join's folder
//! move, are removed; snapshot-only changes and a missing request branch are refused with nothing removed.
//! Drives the ccwuji binary against real git and the crates below cli; the cli lane owns it.
//! Tests to write (not written here):
//! - a file the snapshot cap refuses counts as unsaved: exit 3, the cli's facts naming the file and the cap
//!   (cli with snapshot's folder_saved_state);
//! - a request not joined (NotJoined) and a snapshot ref moved under the op (RemovedRefsLeft): the cli's why and
//!   next, never folders' FolderError Display text;
//! - a join-<zone> lock held by a live pid: exit 4 naming the holder's pid, host and since (cli with oplog's locks).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use wuji_system::System;
use crate::support::{Config, OwnDir, ZoneConfig, with_op_log, with_store, write_fixture_config, CHILD_ENV};
use folders::FolderSetup;
use gitio::Git;
use wuji_api::{GitFolder, GitRefs, GitRepo, LogOps};
use wuji_types::{Oid, OpRecord, SweepEstimate};
use testkit::{raw_git, RawGitOpts, TestRepo};
use std::time::Duration;

const ACTOR: &str = "harness";
const REQUEST: &str = "refs/heads/req/core/task";

/// The request's snapshot ref, named by folders' own builder.
fn snap() -> String {
    wuji_types::snap_ref("core", "task").unwrap()
}

struct Fixture {
    repo: TestRepo,
    /// The children's TMPDIR, TMP and TEMP, outside the repository so ccvcslib's git-slots folder never lands in it.
    tmp: OwnDir,
    git: Git,
    common: PathBuf,
    request: PathBuf,
    request_tip: Oid,
    snap: Oid,
}

impl Fixture {
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let tmp = OwnDir::new();
        let git = Git::new(&repo.path);
        fs::create_dir_all(repo.path.join("src/a")).unwrap();
        fs::create_dir_all(repo.path.join("src/b")).unwrap();
        fs::write(repo.path.join("Cargo.toml"), b"[workspace]\n").unwrap();
        fs::write(repo.path.join("src/a/a.txt"), b"a\n").unwrap();
        fs::write(repo.path.join("src/b/b.txt"), b"b\n").unwrap();
        raw_git(&repo.path, &["add", "-A"], &RawGitOpts::default());
        raw_git(&repo.path, &["commit", "-qm", "base"], &RawGitOpts::default());
        let base = git.rev_parse("HEAD").unwrap().unwrap();
        raw_git(&repo.path, &["branch", "zone/core", base.as_str()], &RawGitOpts::default());
        let common = git.common_dir().unwrap();
        write_fixture_config(git.repo(), &Config {
            origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
            zones: BTreeMap::from([("core".into(), ZoneConfig { paths: vec!["src/a".into()] })]),
            root_files: vec!["Cargo.toml".into()], build_dirs: vec![], cap_bytes: wuji_types::DEFAULT_SIZE_CAP,
            floor_bytes: 0, formatter: None,
        }).unwrap();
        let request = repo.path.join("request-folder");
        with_op_log(&git, &common, |log| {
            log.recover().unwrap();
            folders::make_request_folder_waiting(&setup(&git, &request), log, "core", "task", &paths(), wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
        });
        let saved = command(&repo.path, &tmp.0, &request).args(["save", "Start the task"]).output().unwrap();
        assert!(saved.status.success(), "fixture save: {}", text(&saved));
        let request_tip = git.read_ref(REQUEST).unwrap().unwrap();
        assert_eq!(request_tip, base, "a save with nothing changed keeps the request at the zone's tip");
        let snap = git.read_ref(&snap()).unwrap().unwrap();
        Self { repo, tmp, git, common, request, request_tip, snap }
    }

    /// `ccwuji --actor harness --json folder remove <path>`, run in the repository's main checkout.
    fn remove(&self, path: &Path) -> Output {
        command(&self.repo.path, &self.tmp.0, &self.repo.path)
            .args(["--actor", ACTOR, "--json", "folder", "remove", path.to_str().unwrap()]).output().unwrap()
    }

    /// The request folder, its branch and its snapshot ref are as the fixture left them.
    fn assert_request_untouched(&self, out: &str) {
        assert!(self.request.join("src/a/a.txt").exists(), "{out}");
        assert_eq!(self.git.read_ref(REQUEST).unwrap(), Some(self.request_tip.clone()), "{out}");
        assert_eq!(self.git.read_ref(&snap()).unwrap(), Some(self.snap.clone()), "{out}");
    }
}

fn paths() -> Vec<String> {
    vec!["src/a".into(), "Cargo.toml".into()]
}

fn setup<'a>(git: &'a Git, path: &Path) -> FolderSetup<'a, Git> {
    FolderSetup {
        git, path: path.into(), floor_bytes: 0, sweep: SweepEstimate { bytes: 0, reason: None },
        fs: &System, actor: "fixture".into(),
    }
}

fn command(root: &Path, tmp: &Path, cwd: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    command.current_dir(cwd).env_clear().envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root).env("TMPDIR", tmp)
        .env("TMP", tmp).env("TEMP", tmp)
        .env("CODETEAM_SESSION", "folder-remove-test").stdin(Stdio::null());
    command
}

fn text(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

/// The string member `key` of the one JSON report on stdout; outcome and next come before any member a verb adds.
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

fn ops(common: &Path) -> Vec<OpRecord> {
    with_store(common, oplog::read_op_log_in).unwrap().records
}

/// The path git lists for the worktree with `branch` checked out: the form the cli names a folder by.
fn listed_path(git: &Git, branch: &str) -> PathBuf {
    git.worktree_list().unwrap().into_iter().find(|w| w.branch.as_deref() == Some(branch)).unwrap().path
}

#[test]
fn remove_is_busy_while_the_folders_lock_is_held_and_removes_once_released() {
    let fx = Fixture::new();
    let holder = wuji_types::LockRecord {
        start: None,
        pid: std::process::id(),
        host: oplog_files::host_name().unwrap(),
        key: "folder-remove-held".into(),
        since: 1700000000,
    };
    let lock = with_store(&fx.common, |store| {
        oplog::acquire_lock_in(store, &wuji_types::LockName::Folders, &holder)
    }).unwrap();
    let remove = || command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["folder", "remove", fx.request.to_str().unwrap(), "--json", "--actor", ACTOR])
        .env("WUJI_FOLDERS_WAIT_SECS", "0").output().unwrap();

    let refused = remove();
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(4), "{out}");
    let report = crate::json::check(refused, "folder", 4, "busy");
    assert!(report.strings("lines").last().unwrap().ends_with("; nothing set aside"), "{:?}", report.strings("lines"));
    assert_eq!(report.text("owner"), format!("pid {} on {}", holder.pid, holder.host));
    assert_eq!(report.number("holder_pid"), u64::from(holder.pid));
    assert_eq!(report.text("holder_key"), holder.key);
    assert!(fx.request.is_dir(), "{out}");
    fx.assert_request_untouched(&out);

    crate::support::release_held_lock(&lock).unwrap();
    let removed = remove();
    let out = text(&removed);
    assert_eq!(removed.status.code(), Some(0), "{out}");
    assert_eq!(member(&removed, "outcome"), "removed", "{out}");
    assert_eq!(member(&removed, "presence"), "present", "{out}");
    assert!(!fx.request.exists(), "{out}");
    assert_eq!(fx.git.worktree_list().unwrap().len(), 1, "{out}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), None, "{out}");
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), None, "{out}");
}

#[test]
fn a_request_contained_in_its_zone_is_removed_without_an_origin() {
    let fx = Fixture::new();
    let path = fx.common.join("wuji/config.json");
    let mut config: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    config.as_object_mut().unwrap().remove("origin_branch");
    fs::write(&path, serde_json::to_vec(&config).unwrap()).unwrap();
    let output = fx.remove(&fx.request);
    crate::json::check(output, "folder", 0, "removed");
    assert!(!fx.request.exists());
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), None);
}

#[test]
fn a_checkout_contained_in_its_parent_is_removed_with_or_without_an_origin() {
    let mut failed = Vec::new();
    for origin in ["configured", "absent"] {
        let result = std::panic::catch_unwind(|| {
            let fx = Fixture::new();
            let checkout = fx.repo.path.join("checkout-folder");
            let made = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
                .args(["--actor", ACTOR, "--json", "folder", "new", checkout.to_str().unwrap(),
                    "--parent", "main", "--branch", "feature/x", "--paths", "src/a"])
                .output().unwrap();
            crate::json::check(made, "folder", 0, "made");
            assert_eq!(fx.git.read_ref("refs/heads/feature/x").unwrap().unwrap(), fx.git.read_ref("refs/heads/main").unwrap().unwrap());
            if origin == "absent" {
                let path = fx.common.join("wuji/config.json");
                let mut config: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                config.as_object_mut().unwrap().remove("origin_branch");
                fs::write(&path, serde_json::to_vec(&config).unwrap()).unwrap();
            }
            crate::json::check(fx.remove(&checkout), "folder", 0, "removed");
            assert!(!checkout.exists());
            assert_eq!(fx.git.read_ref("refs/heads/feature/x").unwrap(), None);
        });
        if result.is_err() { failed.push(origin); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_joined_saved_request_folder_is_removed_with_its_branch_and_snapshot_ref() {
    let fx = Fixture::new();
    let before = ops(&fx.common).len();
    let removed = fx.remove(&fx.request);
    let out = text(&removed);
    assert_eq!(removed.status.code(), Some(0), "{out}");
    assert_eq!(member(&removed, "outcome"), "removed", "{out}");
    assert_eq!(member(&removed, "presence"), "present", "{out}");
    let next = member(&removed, "next");
    assert_eq!(next, "nothing more for this request", "{out}");
    assert_harness_next(&next);
    let report = crate::json::check(removed, "folder", 0, "removed");
    assert!(report.is_null("kept"));
    assert!(!fx.request.exists(), "{out}");
    assert_eq!(fx.git.worktree_list().unwrap().len(), 1, "only the main checkout is left: {out}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), None, "{out}");
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), None, "{out}");
    let all = ops(&fx.common);
    let logged = &all[before..];
    assert!(logged.iter().any(|r| r.kind == "folder-remove"), "no folder-remove op: {logged:?}\n{out}");
    for record in logged {
        assert_eq!(record.actor, ACTOR, "op {} ({}) logged by another actor: {out}", record.op_id, record.kind);
    }
}

#[test]
fn content_joined_request_reports_the_kept_branch() {
    for (on, target, json) in [
        ("zone", "refs/heads/zone/core", false),
        ("zone", "refs/heads/zone/core", true),
        ("origin", "refs/heads/main", false),
        ("origin", "refs/heads/main", true),
    ] {
        let fx = Fixture::new();
        fs::write(fx.request.join("src/a/a.txt"), b"request work\n").unwrap();
        let saved = command(&fx.repo.path, &fx.tmp.0, &fx.request)
            .args(["--json", "save", "Save request work"]).output().unwrap();
        assert_eq!(saved.status.code(), Some(0), "{}", text(&saved));
        let tip = fx.git.read_ref(REQUEST).unwrap().unwrap();
        let tree = raw_git(&fx.request, &["rev-parse", "HEAD^{tree}"], &RawGitOpts::default()).stdout;
        let tree = std::str::from_utf8(&tree).unwrap().trim();
        let squashed = raw_git(
            &fx.repo.path,
            &["commit-tree", tree, "-p", fx.request_tip.as_str(), "-m", "squashed request"],
            &RawGitOpts::default(),
        ).stdout;
        let squashed = std::str::from_utf8(&squashed).unwrap().trim();
        assert_ne!(squashed, tip.as_str(), "{on}, json={json}");
        raw_git(&fx.repo.path, &["checkout", "--detach", "HEAD"], &RawGitOpts::default());
        raw_git(&fx.repo.path, &["update-ref", target, squashed], &RawGitOpts::default());

        let output = if json {
            fx.remove(&fx.request)
        } else {
            command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
                .args(["--actor", ACTOR, "folder", "remove", fx.request.to_str().unwrap()]).output().unwrap()
        };
        assert_eq!(output.status.code(), Some(0), "{on}, json={json}: {}", text(&output));
        let prefix = format!("removed {}: its changes are on {on}; its branch tip is kept at ", fx.request.display());
        let kept_ref = if json {
            let ref_name = member(&output, "ref");
            let report = crate::json::check(output, "folder", 0, "removed");
            assert_eq!(report.strings("lines"), &[format!("{prefix}{ref_name}")]);
            assert_eq!(report.object("kept"), &[
                ("ref".to_string(), crate::json::Value::Text(ref_name.clone())),
                ("on".to_string(), crate::json::Value::Text(on.to_string())),
            ]);
            ref_name
        } else {
            let stdout = std::str::from_utf8(&output.stdout).unwrap();
            stdout.lines().find_map(|line| line.strip_prefix(&prefix))
                .unwrap_or_else(|| panic!("missing removal line: {stdout}")).to_string()
        };
        assert!(kept_ref.starts_with("refs/wuji/dropped/core/task/"), "{kept_ref}");
        assert!(kept_ref.ends_with("/branch"), "{kept_ref}");
        assert_eq!(fx.git.read_ref(&kept_ref).unwrap(), Some(tip));
    }
}

#[test]
fn a_joined_request_that_never_saved_is_removed() {
    let fx = Fixture::new();
    let request = fx.repo.path.join("never-saved");
    let branch = "refs/heads/req/core/never-saved";
    let snapshot = wuji_types::snap_ref("core", "never-saved").unwrap();
    with_op_log(&fx.git, &fx.common, |log| {
        log.recover().unwrap();
        folders::make_request_folder_waiting(&setup(&fx.git, &request), log, "core", "never-saved", &paths(), wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} })
            .unwrap();
    });
    fs::write(request.join("src/a/a.txt"), b"committed without save\n").unwrap();
    raw_git(&request, &["add", "src/a/a.txt"], &RawGitOpts::default());
    raw_git(&request, &["commit", "-qm", "work without save"], &RawGitOpts::default());
    let tip = fx.git.read_ref(branch).unwrap().unwrap();
    raw_git(&fx.repo.path, &["update-ref", "refs/heads/zone/core", tip.as_str()], &RawGitOpts::default());
    assert_eq!(fx.git.read_ref(&snapshot).unwrap(), None);

    let removed = fx.remove(&request);
    let out = text(&removed);
    assert_eq!(removed.status.code(), Some(0), "{out}");
    assert_eq!(member(&removed, "outcome"), "removed", "{out}");
    assert!(!request.exists(), "{out}");
    assert_eq!(fx.git.read_ref(branch).unwrap(), None, "{out}");
}

#[test]
fn a_joined_request_with_a_snapshot_older_than_its_folder_move_is_removed() {
    let fx = Fixture::new();
    fs::write(fx.request.join("src/a/a.txt"), b"request work\n").unwrap();
    let saved = command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .args(["--json", "save", "Save request work"]).output().unwrap();
    assert_eq!(saved.status.code(), Some(0), "{}", text(&saved));
    let snapshot = fx.git.read_ref(&snap()).unwrap().unwrap();
    fs::write(fx.repo.path.join("src/a/upstream.txt"), b"zone work\n").unwrap();
    raw_git(&fx.repo.path, &["add", "src/a/upstream.txt"], &RawGitOpts::default());
    raw_git(&fx.repo.path, &["commit", "-qm", "zone work"], &RawGitOpts::default());
    let zone = fx.git.rev_parse("HEAD").unwrap().unwrap();
    raw_git(&fx.repo.path, &["update-ref", "refs/heads/zone/core", zone.as_str()], &RawGitOpts::default());
    let joined = command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .args(["--json", "join"]).output().unwrap();
    assert_eq!(joined.status.code(), Some(0), "{}", text(&joined));
    assert_eq!(member(&joined, "outcome"), "rebased", "{}", text(&joined));
    let tip = fx.git.read_ref(REQUEST).unwrap().unwrap();
    raw_git(&fx.repo.path, &["update-ref", "refs/heads/zone/core", tip.as_str()], &RawGitOpts::default());
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(snapshot.clone()));
    let snapshot_tree =
        raw_git(&fx.repo.path, &["rev-parse", &format!("{snapshot}^{{tree}}")], &RawGitOpts::default()).stdout;
    let tip_tree = raw_git(&fx.repo.path, &["rev-parse", &format!("{tip}^{{tree}}")], &RawGitOpts::default()).stdout;
    assert_ne!(snapshot_tree, tip_tree);
    assert_eq!(fs::read(fx.request.join("src/a/upstream.txt")).unwrap(), b"zone work\n");

    let removed = fx.remove(&fx.request);
    let out = text(&removed);
    assert_eq!(removed.status.code(), Some(0), "{out}");
    assert_eq!(member(&removed, "outcome"), "removed", "{out}");
    assert!(!fx.request.exists(), "{out}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), None, "{out}");
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), None, "{out}");
}

#[test]
fn a_joined_request_with_snapshot_only_changes_is_refused() {
    let fx = Fixture::new();
    fs::write(fx.request.join("src/a/a.txt"), b"snapshot only\n").unwrap();
    let snapshot = command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .args(["--json", "--actor", "core/task", "snapshot"]).output().unwrap();
    assert_eq!(snapshot.status.code(), Some(0), "{}", text(&snapshot));
    assert_eq!(member(&snapshot, "outcome"), "snapshotted", "{}", text(&snapshot));
    let snapshot = fx.git.read_ref(&snap()).unwrap().unwrap();
    assert_ne!(snapshot, fx.snap);
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.request_tip.clone()));
    let snapshot_file =
        raw_git(&fx.repo.path, &["show", &format!("{snapshot}:src/a/a.txt")], &RawGitOpts::default()).stdout;
    let tip_file =
        raw_git(&fx.repo.path, &["show", &format!("{}:src/a/a.txt", fx.request_tip)], &RawGitOpts::default()).stdout;
    assert_eq!(snapshot_file, b"snapshot only\n");
    assert_eq!(tip_file, b"a\n");

    let refused = fx.remove(&fx.request);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    assert_eq!(member(&refused, "next"), "repeat once the folder's work is saved", "{out}");
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"snapshot only\n", "{out}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.request_tip.clone()), "{out}");
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(snapshot), "{out}");
}

#[test]
fn a_present_request_with_a_missing_branch_is_refused() {
    let fx = Fixture::new();
    raw_git(&fx.repo.path, &["update-ref", "-d", REQUEST], &RawGitOpts::default());
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), None);
    let refused = fx.remove(&fx.request);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    assert_eq!(member(&refused, "next"), "make the request folder again, then ccwuji folder", "{out}");
    let report = crate::json::check(refused, "folder", 3, "refused");
    assert_eq!(report.strings("lines"), &["the branch refs/heads/req/core/task does not exist"]);
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"a\n");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), None);
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), Some(fx.snap.clone()));
}

#[test]
fn a_request_folder_with_unsaved_work_is_refused_and_nothing_is_removed() {
    let fx = Fixture::new();
    fs::write(fx.request.join("src/a/a.txt"), b"unsaved\n").unwrap();
    let before = ops(&fx.common).len();
    let refused = fx.remove(&fx.request);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    let next = member(&refused, "next");
    assert_eq!(next, "repeat once the folder's work is saved", "{out}");
    assert_harness_next(&next);
    fx.assert_request_untouched(&out);
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"unsaved\n", "{out}");
    assert_eq!(ops(&fx.common).len(), before, "{out}");
}

#[test]
fn a_request_folder_with_attempts_left_is_refused_naming_keep_and_drop() {
    let fx = Fixture::new();
    let tries = fx.repo.path.join("tries");
    with_op_log(&fx.git, &fx.common, |log| {
        log.recover().unwrap();
        folders::make_attempts_waiting(&setup(&fx.git, &tries), log, "core", "task", &paths(), 1, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    let try_branch = fx.git.read_ref("refs/heads/try/core/task/1").unwrap();
    assert!(try_branch.is_some());
    let before = ops(&fx.common).len();
    let refused = fx.remove(&fx.request);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    let next = member(&refused, "next");
    assert!(next.contains("ccwuji folder keep"), "{out}");
    assert!(next.contains("ccwuji folder drop"), "{out}");
    assert_harness_next(&next);
    fx.assert_request_untouched(&out);
    assert!(tries.join("try-1").exists(), "{out}");
    assert_eq!(fx.git.read_ref("refs/heads/try/core/task/1").unwrap(), try_branch, "{out}");
    assert_eq!(ops(&fx.common).len(), before, "{out}");
}

#[test]
fn attempt_unborn_head_remove_refuses_with_try_branch_next() {
    let fx = Fixture::new();
    let tries = fx.repo.path.join("tries");
    with_op_log(&fx.git, &fx.common, |log| {
        log.recover().unwrap();
        folders::make_attempts_waiting(&setup(&fx.git, &tries), log, "core", "task", &paths(), 1, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    let attempt = tries.join("try-1");
    raw_git(&attempt, &["checkout", "--orphan", "unborn-test"], &RawGitOpts::default());
    let branch = fx.git.read_ref("refs/heads/try/core/task/1").unwrap();
    assert!(branch.is_some());
    let r = crate::json::check(fx.remove(&attempt), "folder", 3, "refused");
    assert_eq!(r.text("owner"), "the folder's HEAD");
    assert_eq!(r.strings("lines"), &[format!("HEAD of the folder {} has no commit", attempt.display())]);
    assert!(attempt.exists());
    assert_eq!(fx.git.read_ref("refs/heads/try/core/task/1").unwrap(), branch);
    assert_eq!(
        r.text("next"),
        "check out the branch try/core/task/1 in the attempt's folder, then repeat the same command"
    );
}

#[test]
fn a_zone_folder_is_refused_and_nothing_is_removed() {
    let fx = Fixture::new();
    let zone = fx.repo.path.join("zone-folder");
    with_op_log(&fx.git, &fx.common, |log| {
        log.recover().unwrap();
        folders::make_zone_folder_waiting(&setup(&fx.git, &zone), log, "core", &paths(), None, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    let zone_tip = fx.git.read_ref("refs/heads/zone/core").unwrap();
    let before = ops(&fx.common).len();
    let refused = fx.remove(&zone);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    assert_harness_next(&member(&refused, "next"));
    assert!(zone.join("src/a/a.txt").exists(), "{out}");
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), zone_tip, "{out}");
    fx.assert_request_untouched(&out);
    assert_eq!(ops(&fx.common).len(), before, "{out}");
}

#[test]
fn a_path_with_no_worktree_is_not_a_folder_owned_by_this_request() {
    let fx = Fixture::new();
    let nowhere = fx.repo.path.join("no-folder-here");
    let refused = fx.remove(&nowhere);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "not-a-folder", "{out}");
    assert_eq!(member(&refused, "owner"), "this request", "{out}");
    assert_eq!(member(&refused, "next"), "ask the zone coordinator for a new request folder", "{out}");
    let plain = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "folder", "remove", nowhere.to_str().unwrap()]).output().unwrap();
    assert_eq!(plain.status.code(), Some(3), "{}", text(&plain));
    assert!(
        String::from_utf8_lossy(&plain.stdout).lines().any(|line| line == "owner: this request"),
        "{}",
        text(&plain)
    );
    fx.assert_request_untouched(&out);
}

#[test]
fn a_joined_request_folder_deleted_by_hand_is_removed_as_gone() {
    let fx = Fixture::new();
    let listed = listed_path(&fx.git, REQUEST);
    fs::remove_dir_all(&fx.request).unwrap();
    let before = ops(&fx.common).len();
    let r = crate::json::check(fx.remove(&fx.request), "folder", 0, "removed");
    assert_eq!(r.text("presence"), "gone");
    assert_eq!(
        r.strings("lines"),
        &[format!(
            "removed {}: its folder was already gone; its worktree entry, branch and snapshot ref are removed",
            listed.display()
        )]
    );
    assert_eq!(r.text("next"), "nothing more for this request");
    assert_eq!(fx.git.worktree_list().unwrap().len(), 1, "only the main checkout is left");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), None);
    assert_eq!(fx.git.read_ref(&snap()).unwrap(), None);
    let all = ops(&fx.common);
    let logged = &all[before..];
    assert!(logged.iter().any(|r| r.kind == "folder-remove" && r.actor == ACTOR), "{logged:?}");
}

#[cfg(unix)]
#[test]
fn a_request_folder_whose_parent_refuses_reading_is_unreachable_and_nothing_changes() {
    use std::os::unix::fs::PermissionsExt;
    let fx = Fixture::new();
    let shut = fx.repo.path.join("shut");
    fs::create_dir_all(&shut).unwrap();
    let other = shut.join("other");
    with_op_log(&fx.git, &fx.common, |log| {
        log.recover().unwrap();
        folders::make_request_folder_waiting(&setup(&fx.git, &other), log, "core", "other", &paths(), wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    let branch = "refs/heads/req/core/other";
    let tip = fx.git.read_ref(branch).unwrap();
    let listed = listed_path(&fx.git, branch);
    let before = ops(&fx.common).len();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
    let out = fx.remove(&other);
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
    let r = crate::json::check(out, "folder", 3, "refused");
    let lines = r.strings("lines");
    assert!(lines[0].starts_with(&format!("{} cannot be reached: ", listed.display())), "{lines:?}");
    assert_eq!(lines[1..], ["nothing changed".to_string()], "{lines:?}");
    let next = r.text("next");
    assert_eq!(
        next,
        format!(
            "reach the volume it was on, then repeat; if it was deleted from a volume that came back under another \
             identity, unlock and prune it by hand (git worktree unlock {}, git worktree prune) and the next ccwuji \
             sweep --actor <name> deletes its joined branch",
            listed.display()
        )
    );
    assert_harness_next(next);
    assert!(other.join("src/a/a.txt").exists());
    assert_eq!(fx.git.read_ref(branch).unwrap(), tip);
    assert_eq!(fx.git.worktree_list().unwrap().len(), 3, "main checkout, task and other are all still listed");
    assert_eq!(ops(&fx.common).len(), before);
    fx.assert_request_untouched("");
}

macro_rules! force_drop_case {
    ($name:ident, $first:literal, $second:literal) => {
        #[test]
        fn $name() {
            let fx = Fixture::new();
            let before = ops(&fx.common).len();
            let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
                .args(["--actor", ACTOR, "--json", "folder", "remove", fx.request.to_str().unwrap(), $first, $second])
                .output().unwrap();
            assert_eq!(out.status.code(), Some(2), "{}", text(&out));
            fx.assert_request_untouched(&text(&out));
            assert_eq!(ops(&fx.common).len(), before);
        }
    };
}

force_drop_case!(force_remove_force_then_drop_is_usage_error, "--force", "--drop");
force_drop_case!(force_remove_drop_then_force_is_usage_error, "--drop", "--force");

#[cfg(unix)]
#[test]
fn force_remove_unreachable_folder_changes_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let fx = Fixture::new();
    let shut = fx.repo.path.join("shut");
    fs::create_dir_all(&shut).unwrap();
    let other = shut.join("other");
    with_op_log(&fx.git, &fx.common, |log| {
        folders::make_request_folder_waiting(&setup(&fx.git, &other), log, "core", "other", &paths(), wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    let tip = fx.git.read_ref("refs/heads/req/core/other").unwrap();
    let before = ops(&fx.common).len();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "--json", "folder", "remove", other.to_str().unwrap(), "--force"])
        .output().unwrap();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out.status.code(), Some(3), "{}", text(&out));
    assert!(other.join("src/a/a.txt").exists());
    assert_eq!(fx.git.read_ref("refs/heads/req/core/other").unwrap(), tip);
    assert_eq!(fx.git.worktree_list().unwrap().len(), 3);
    assert_eq!(ops(&fx.common).len(), before);
    fx.assert_request_untouched(&text(&out));
}

#[test]
fn force_remove_with_join_lock_held_changes_nothing() {
    let fx = Fixture::new();
    let record = wuji_types::LockRecord {
        start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "held-by-test".into(), since: 1,
    };
    crate::support::join_wait(&fx.common, 0);
    let lock = with_store(&fx.common, |store| {
        oplog::acquire_lock_in(store, &wuji_types::LockName::Join("core".into()), &record)
    }).unwrap();
    let before = ops(&fx.common).len();
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "--json", "folder", "remove", fx.request.to_str().unwrap(), "--force"])
        .output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{}", text(&out));
    fx.assert_request_untouched(&text(&out));
    assert!(lock.path.exists());
    assert_eq!(ops(&fx.common).len(), before);
}

#[cfg(unix)]
#[test]
fn force_remove_when_git_fails_changes_nothing() {
    let fx = Fixture::new();
    let bin = fx.tmp.0.join("force-git-shim");
    fs::create_dir_all(&bin).unwrap();
    testkit::write_git_path_shim(&bin, b"if has_arg show-ref \"$@\" && has_arg refs/wuji/snap/core/task \"$@\" && [ \"$(pwd -P)\" = \"$FORCE_COMMON_DIR\" ]; then exit 1; fi\nexec \"$real_git\" \"$@\"\n").unwrap();
    let before = ops(&fx.common).len();
    let mut cmd = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path);
    cmd.env("PATH", testkit::path_with_first(&bin))
        .env("FORCE_COMMON_DIR", fs::canonicalize(&fx.common).unwrap())
        .args(["--actor", ACTOR, "--json", "folder", "remove", fx.request.to_str().unwrap(), "--force"]);
    crate::support::pass_testkit_real_git(&mut cmd);
    let out = cmd.output().unwrap();
    assert_eq!(out.status.code(), Some(5), "{}", text(&out));
    fx.assert_request_untouched(&text(&out));
    assert_eq!(ops(&fx.common).len(), before);
}

#[cfg(unix)]
#[test]
fn force_remove_through_symlinked_parent() {
    use std::os::unix::fs::symlink;
    let fx = Fixture::new();
    let real = fx.repo.path.join("real-parent");
    let link = fx.repo.path.join("linked-parent");
    fs::create_dir(&real).unwrap();
    symlink(&real, &link).unwrap();
    let request = real.join("other");
    with_op_log(&fx.git, &fx.common, |log| {
        folders::make_request_folder_waiting(&setup(&fx.git, &request), log, "core", "other", &paths(), wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    fs::write(request.join("src/a/a.txt"), b"unsaved work\n").unwrap();
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "--json", "folder", "remove", link.join("other").to_str().unwrap(), "--force"])
        .output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(member(&out, "outcome"), "removed");
    assert!(!request.exists());
    assert_eq!(fx.git.read_ref("refs/heads/req/core/other").unwrap(), None);
}

#[test]
fn force_remove_plain_names_kept_root() {
    let fx = Fixture::new();
    fs::write(fx.request.join("src/a/a.txt"), b"unsaved work\n").unwrap();
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "folder", "remove", fx.request.to_str().unwrap(), "--force"])
        .output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let prefix = format!("removed {} by --force: its work is kept at ", fx.request.display());
    let line = stdout.lines().find(|line| line.starts_with(&prefix)).unwrap();
    let root = line.strip_prefix(&prefix).unwrap();
    assert!(root.starts_with("refs/wuji/dropped/core/task/"));
    assert!(!root.ends_with('/'));
    assert_eq!(line, format!("removed {} by --force: its work is kept at {root}", fx.request.display()));
    assert!(fx.git.read_ref(&format!("{root}/branch")).unwrap().is_some());
    assert!(!fx.request.exists());
}

#[test]
fn force_remove_over_cap_file_refuses_without_removing_work() {
    let fx = crate::set_aside_support::Fixture::with_cap(false, 4);
    let file = fx.request.join("src/big.bin");
    fs::write(&file, b"larger than cap").unwrap();
    let tip = fx.git.read_ref(REQUEST).unwrap();
    let out = fx.run(&fx.repo.path, &["folder", "remove", fx.request.to_str().unwrap(), "--force"]);
    let report = crate::json::check(out, "folder", 3, "refused");
    assert_eq!(report.strings("lines"), &[format!(
        "{} holds files the snapshot size cap of 4 bytes refused: src/big.bin; they are in no snapshot",
        fx.request.display()
    )]);
    assert_eq!(report.text("next"), "move them out of the folder, then repeat");
    assert!(fx.request.exists());
    assert_eq!(fs::read(file).unwrap(), b"larger than cap");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), tip);
    assert!(fx.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[test]
fn force_remove_unborn_head_fails_without_removing_work() {
    let fx = Fixture::new();
    raw_git(&fx.request, &["checkout", "--orphan", "unborn-test"], &RawGitOpts::default());
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "--json", "folder", "remove", fx.request.to_str().unwrap(), "--force"])
        .output().unwrap();
    let report = crate::json::check(out, "folder", 5, "failed");
    assert_eq!(report.strings("lines"), &["Wuji cannot snapshot a folder with no commit yet, so nothing was removed"]);
    assert_eq!(report.text("next"), "commit its work in the folder with git (ccwuji save also needs a first commit), then repeat");
    fx.assert_request_untouched("");
    assert!(fx.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[test]
fn force_remove_saved_zone_folder_removes_it_and_keeps_the_zone_tip() {
    let fx = Fixture::new();
    let zone = fx.repo.path.join("zone-folder");
    with_op_log(&fx.git, &fx.common, |log| {
        log.recover().unwrap();
        folders::make_zone_folder_waiting(&setup(&fx.git, &zone), log, "core", &paths(), None, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    let zone_tip = fx.git.read_ref("refs/heads/zone/core").unwrap().unwrap();
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "--json", "folder", "remove", zone.to_str().unwrap(), "--force"])
        .output().unwrap();
    crate::json::check(out, "folder", 0, "removed");
    assert!(!zone.exists());
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), None);
    assert!(fx.git.list_refs("refs/wuji/dropped/zone/core/").unwrap().iter().any(|(oid, _)| *oid == zone_tip));
}

#[test]
fn force_remove_unsaved_zone_folder_fails_and_removes_nothing() {
    let fx = Fixture::new();
    let zone = fx.repo.path.join("zone-folder");
    with_op_log(&fx.git, &fx.common, |log| {
        log.recover().unwrap();
        folders::make_zone_folder_waiting(&setup(&fx.git, &zone), log, "core", &paths(), None, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    let zone_tip = fx.git.read_ref("refs/heads/zone/core").unwrap();
    let file = zone.join("src/a/new.txt");
    fs::write(&file, b"unsaved work\n").unwrap();
    assert_eq!(fx.git.status_paths(&zone).unwrap().untracked, [PathBuf::from("src/a/new.txt")]);
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "--json", "folder", "remove", zone.to_str().unwrap(), "--force"])
        .output().unwrap();
    let report = crate::json::check(out, "folder", 5, "failed");
    assert_eq!(report.strings("lines"), &[
        "Wuji cannot snapshot a zone folder's unsaved work, so nothing was removed", "src/a/new.txt",
    ]);
    assert_eq!(report.text("next"), "move its unsaved work out of the folder, then repeat");
    assert_eq!(fs::read(&file).unwrap(), b"unsaved work\n");
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), zone_tip);
    assert!(fx.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
    fx.assert_request_untouched("");
}

#[test]
fn force_remove_staged_zone_folder_fails_and_removes_nothing() {
    let fx = Fixture::new();
    let zone = fx.repo.path.join("zone-folder");
    with_op_log(&fx.git, &fx.common, |log| {
        log.recover().unwrap();
        folders::make_zone_folder_waiting(&setup(&fx.git, &zone), log, "core", &paths(), None, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    });
    let zone_tip = fx.git.read_ref("refs/heads/zone/core").unwrap();
    let file = zone.join("src/a/a.txt");
    fs::write(&file, b"staged work\n").unwrap();
    raw_git(&zone, &["add", "src/a/a.txt"], &RawGitOpts::default());
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "--json", "folder", "remove", zone.to_str().unwrap(), "--force"])
        .output().unwrap();
    let report = crate::json::check(out, "folder", 5, "failed");
    assert_eq!(report.strings("lines"), &[
        "Wuji cannot snapshot a zone folder's unsaved work, so nothing was removed", "src/a/a.txt",
    ]);
    assert_eq!(fs::read(&file).unwrap(), b"staged work\n");
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), zone_tip);
    assert!(fx.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn remove_worktree_list_failure_fails_without_removing_work() {
    let mut failures = Vec::new();
    for (form, flag) in [("plain", None), ("drop", Some("--drop")), ("force", Some("--force"))] {
        let result = std::panic::catch_unwind(|| {
            let fx = Fixture::new();
            let bin = fx.tmp.0.join("worktree-list-git-shim");
            fs::create_dir_all(&bin).unwrap();
            testkit::write_git_path_shim(&bin, b"if has_arg worktree \"$@\" && has_arg list \"$@\"; then echo fired > \"$WUJI_SHIM_MARKER\"; echo worktree-list-shim-fired >&2; exit 1; fi\nexec \"$real_git\" \"$@\"\n").unwrap();
            let marker = fx.tmp.0.join("worktree-list-fired");
            let mut cmd = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path);
            cmd.env("PATH", testkit::path_with_first(&bin)).env("WUJI_SHIM_MARKER", &marker)
                .args(["--actor", ACTOR, "--json", "folder", "remove", fx.request.to_str().unwrap()]);
            if let Some(flag) = flag { cmd.arg(flag); }
            crate::support::pass_testkit_real_git(&mut cmd);
            let out = cmd.output().unwrap();
            let output = text(&out);
            assert!(marker.exists(), "{form}: shim did not fire: {output}");
            assert_eq!(out.status.code(), Some(5), "{form}: {output}");
            crate::json::check(out, "folder", 5, "failed");
            fx.assert_request_untouched(&output);
            assert!(fx.git.list_refs("refs/wuji/dropped/").unwrap().is_empty(), "{form}");
        });
        if result.is_err() { failures.push(form); }
    }
    assert!(failures.is_empty(), "failed forms: {failures:?}");
}
