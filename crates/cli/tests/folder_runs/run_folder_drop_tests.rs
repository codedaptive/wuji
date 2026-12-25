// codechi:test rit
//! `ccwuji folder drop`: saved and folderless attempts dropped with the request branch unmoved and snapshots kept,
//! including folderless attempts with no snapshot or a snapshot whose tree differs from the branch tip.
//! Drives the ccwuji binary against real git and the crates below cli; the cli lane owns it.
//! Tests to write (not written here):
//! - a try branch moved under the op (AttemptRefsLeft): the cli's why and next, never folders' FolderError Display
//!   text;
//! - an orphan attempt folder with no trysnap ref (OrphanWithoutSnapshot): exit 3 naming the folder, nothing changed;
//! - a join-<zone> lock held by a live pid: exit 4 naming the holder's pid, host and since (cli with oplog's locks).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use wuji_system::System;
use crate::support::{Config, OwnDir, ZoneConfig, write_fixture_config, CHILD_ENV};
use folders::FolderSetup;
use gitio::Git;
use wuji_api::{GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{Oid, OpRecord, SweepEstimate, TRYSNAP_REF_PREFIX};
use testkit::{raw_git, RawGitOpts, TestRepo};
use std::time::Duration;

const ACTOR: &str = "harness";
const REQUEST: &str = "refs/heads/req/core/task";
const TRY_PREFIX: &str = "refs/heads/try/core/task/";

struct Fixture {
    repo: TestRepo,
    /// The children's TMPDIR, TMP and TEMP, outside the repository so ccvcslib's git-slots folder never lands in it.
    tmp: OwnDir,
    git: Git,
    common: PathBuf,
    request: PathBuf,
    dir: PathBuf,
    request_tip: Oid,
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
            zones: BTreeMap::from([("core".into(), ZoneConfig { paths: vec!["src".into()] })]),
            root_files: vec!["Cargo.toml".into()], build_dirs: vec![], cap_bytes: wuji_types::DEFAULT_SIZE_CAP,
            floor_bytes: 0, formatter: None,
        }).unwrap();
        let request = repo.path.join("request-folder");
        let files = oplog_files::Files::at(&common);
        let log = oplog::Log::new(&git, files.store());
        log.recover().unwrap();
        folders::make_request_folder_waiting(&setup(&git, &request), &log, "core", "task", &paths(), wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
        save(&repo.path, &tmp.0, &request, "Start the task");
        let request_tip = git.read_ref(REQUEST).unwrap().unwrap();
        let dir = repo.path.join("tries");
        Self { repo, tmp, git, common, request, dir, request_tip }
    }

    fn saved_attempts(&self) -> Vec<Oid> {
        let files = oplog_files::Files::at(&self.common);
        let log = oplog::Log::new(&self.git, files.store());
        log.recover().unwrap();
        folders::make_attempts_waiting(&setup(&self.git, &self.dir), &log, "core", "task", &paths(), 2, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} })
            .unwrap();
        (1..=2)
            .map(|k| {
                let folder = self.dir.join(format!("try-{k}"));
                fs::write(folder.join("src/a/a.txt"), format!("attempt {k}\n")).unwrap();
                save(&self.repo.path, &self.tmp.0, &folder, &format!("Attempt {k}"));
                self.git.read_ref(&format!("{TRYSNAP_REF_PREFIX}core/task/{k}")).unwrap().unwrap()
            })
            .collect()
    }

    /// Attempt 1 as a branch only, no folder: try/core/task/1 at the request's tip.
    fn branch_only_attempt(&self) {
        let branch = format!("{TRY_PREFIX}1");
        raw_git(self.git.repo(), &["update-ref", branch.as_str(), self.request_tip.as_str()], &RawGitOpts::default());
    }

    /// `ccwuji --actor harness --json folder drop`, run in the request folder.
    fn drop_attempts(&self) -> Output {
        command(&self.repo.path, &self.tmp.0, &self.request)
            .args(["--actor", ACTOR, "--json", "folder", "drop"]).output().unwrap()
    }

    /// The request branch and folder are as the fixture left them.
    fn assert_request_unmoved(&self, out: &str) {
        assert_eq!(self.git.read_ref(REQUEST).unwrap(), Some(self.request_tip.clone()), "{out}");
        assert_eq!(fs::read(self.request.join("src/a/a.txt")).unwrap(), b"a\n", "{out}");
    }
}

fn paths() -> Vec<String> {
    vec!["src/a".into(), "Cargo.toml".into()]
}

fn save(root: &Path, tmp: &Path, folder: &Path, sentence: &str) {
    let saved = command(root, tmp, folder).args(["save", sentence]).output().unwrap();
    assert!(saved.status.success(), "fixture save in {}: {}", folder.display(), text(&saved));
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
        .env("CODETEAM_SESSION", "folder-drop-test").stdin(Stdio::null());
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
    oplog::read_op_log_in(oplog_files::Files::at(common).store()).unwrap().records
}

/// The dropped attempts' branches are gone by one folder-drop-attempts op, and every op since `before` names the
/// --actor.
fn assert_dropped_by_the_actor(common: &Path, before: usize, out: &str) {
    let all = ops(common);
    let logged = &all[before..];
    assert!(logged.iter().any(|r| r.kind == "folder-drop-attempts"), "no folder-drop-attempts op: {logged:?}\n{out}");
    for record in logged {
        assert_eq!(record.actor, ACTOR, "op {} ({}) logged by another actor: {out}", record.op_id, record.kind);
    }
}

fn assert_folderless_drop_recorded(fx: &Fixture) {
    let records = oplog::read_valued_log_in(oplog_files::Files::at(&fx.common).store()).unwrap().records;
    let done: Vec<_> = records.iter().filter(|r|
        r.record.kind == "folder-drop-attempts" && r.record.phase == wuji_types::OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    assert!(done[0].record.moves.contains(&wuji_types::RefMove {
        refname: "refs/heads/try/core/task/1".into(), old: Some(fx.request_tip.clone()),
        new: Oid::parse(&"0".repeat(fx.request_tip.as_str().len())).unwrap(),
    }));
}

#[cfg(unix)]
#[test]
fn run_folder_drop_answers_an_unreachable_orphan_attempt_folder() {
    use std::os::unix::fs::PermissionsExt;

    let fx = Fixture::new();
    fx.saved_attempts();
    let folder = fs::canonicalize(fx.dir.join("try-1")).unwrap();
    raw_git(fx.git.repo(), &["update-ref", "-d", &format!("{TRY_PREFIX}1")], &RawGitOpts::default());
    let refs = raw_git(fx.git.repo(), &["for-each-ref", "--format=%(refname) %(objectname)"], &RawGitOpts::default()).stdout;
    let permissions = fs::metadata(&fx.dir).unwrap().permissions();
    fs::set_permissions(&fx.dir, fs::Permissions::from_mode(0o000)).unwrap();
    let inaccessible = fs::metadata(&folder).err().map(|e| e.kind());
    let output = command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .args(["--actor", ACTOR, "--json", "folder", "drop"]).output();
    fs::set_permissions(&fx.dir, permissions).unwrap();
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
fn drop_remake_busy_reports_remade_before_nothing_set_aside() {
    let fx = Fixture::new();
    fx.saved_attempts();
    for k in 1..=2 {
        raw_git(fx.git.repo(), &["update-ref", "-d", &format!("{TRY_PREFIX}{k}")], &RawGitOpts::default());
    }
    let admin = fx.git.git_dir(&fx.dir.join("try-2")).unwrap();
    let id = admin.file_name().unwrap().to_str().unwrap();
    let holder = wuji_types::LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "test-held".into(), since: 1 };
    let lock = oplog::acquire_lock_in(oplog_files::Files::at(&fx.common).store(), &wuji_types::LockName::Folder(id.into()), &holder).unwrap();
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .env("WUJI_FOLDERS_WAIT_SECS", "0").args(["--actor", ACTOR, "--json", "folder", "drop"]).output().unwrap();
    oplog::release_lock_in(oplog_files::Files::of_lock(&lock.path).store(), &lock).unwrap();
    let report = crate::json::check(out, "folder", 4, "busy");
    let lines = report.strings("lines");
    assert_eq!(lines.first().unwrap(), &format!("re-made the orphan attempt folder {}", fx.dir.join("try-1").display()));
    assert!(lines.last().unwrap().ends_with("; nothing set aside"), "{lines:?}");
}

#[test]
fn saved_attempts_are_dropped_with_the_request_unmoved_and_their_snapshots_kept() {
    let fx = Fixture::new();
    let trysnaps = fx.saved_attempts();
    let before = ops(&fx.common).len();
    let dropped = fx.drop_attempts();
    let out = text(&dropped);
    assert_eq!(dropped.status.code(), Some(0), "{out}");
    assert_eq!(member(&dropped, "outcome"), "dropped", "{out}");
    assert_harness_next(&member(&dropped, "next"));
    fx.assert_request_unmoved(&out);
    assert!(!fx.dir.join("try-1").exists(), "{out}");
    assert!(!fx.dir.join("try-2").exists(), "{out}");
    assert!(fx.git.list_refs(TRY_PREFIX).unwrap().is_empty(), "{out}");
    for (k, trysnap) in (1..=2).zip(&trysnaps) {
        assert_eq!(fx.git.read_ref(&format!("{TRYSNAP_REF_PREFIX}core/task/{k}")).unwrap().as_ref(), Some(trysnap), "trysnap {k}: {out}");
    }
    assert_dropped_by_the_actor(&fx.common, before, &out);
}

#[test]
fn a_folderless_attempt_with_a_different_snapshot_tree_is_dropped_and_its_snapshot_kept() {
    let fx = Fixture::new();
    fx.branch_only_attempt();
    let made = raw_git(fx.git.repo(), &["hash-object", "-t", "tree", "-w", "--stdin"],
        &RawGitOpts { stdin: Some(Vec::new()), ..RawGitOpts::default() });
    let tree = String::from_utf8(made.stdout).unwrap().trim().to_string();
    assert_ne!(tree, fx.git.commit_info(&fx.request_tip).unwrap().tree.as_str());
    let made = raw_git(fx.git.repo(), &["commit-tree", &tree, "-p", fx.request_tip.as_str(), "-m", "snapshot"],
        &RawGitOpts::default());
    let trysnap = String::from_utf8(made.stdout).unwrap().trim().to_string();
    let trysnap_ref = format!("{TRYSNAP_REF_PREFIX}core/task/1");
    raw_git(fx.git.repo(), &["update-ref", &trysnap_ref, &trysnap], &RawGitOpts::default());
    let before = ops(&fx.common).len();
    let dropped = fx.drop_attempts();
    let out = text(&dropped);
    assert_eq!(dropped.status.code(), Some(0), "{out}");
    assert_eq!(member(&dropped, "outcome"), "dropped", "{out}");
    assert_harness_next(&member(&dropped, "next"));
    fx.assert_request_unmoved(&out);
    assert_eq!(fx.git.read_ref(&format!("{TRY_PREFIX}1")).unwrap(), None, "{out}");
    let kept = fx.git.read_ref(&trysnap_ref).unwrap().map(|oid| oid.as_str().to_string());
    assert_eq!(kept, Some(trysnap), "{out}");
    assert_dropped_by_the_actor(&fx.common, before, &out);
    assert_folderless_drop_recorded(&fx);
}

#[test]
fn a_folderless_attempt_with_no_snapshot_is_dropped() {
    let fx = Fixture::new();
    fx.branch_only_attempt();
    let before = ops(&fx.common).len();
    let dropped = fx.drop_attempts();
    let out = text(&dropped);
    assert_eq!(dropped.status.code(), Some(0), "{out}");
    assert_eq!(member(&dropped, "outcome"), "dropped", "{out}");
    assert_harness_next(&member(&dropped, "next"));
    fx.assert_request_unmoved(&out);
    assert_eq!(fx.git.read_ref(&format!("{TRY_PREFIX}1")).unwrap(), None, "{out}");
    assert_eq!(fx.git.read_ref(&format!("{TRYSNAP_REF_PREFIX}core/task/1")).unwrap(), None, "{out}");
    assert_dropped_by_the_actor(&fx.common, before, &out);
    assert_folderless_drop_recorded(&fx);
}
