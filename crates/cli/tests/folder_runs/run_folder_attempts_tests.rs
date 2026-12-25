// codechi:test rit
//! `ccwuji folder attempts <n> <dir>`: attempt folders made from a request folder at <dir>/try-<k>, each on its try
//! branch at the request's tip; run in a zone folder it is refused, and n = 0 is a usage error. A relative <dir> is
//! taken from the request folder, not the subfolder it is run in, and one that normalizes inside it is a usage error.
//! Drives the ccwuji binary against real git and the crates below cli; the cli lane owns it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use wuji_system::System;
use crate::support::{Config, OwnDir, ZoneConfig, write_fixture_config, CHILD_ENV, FOLDER_USAGE};
use folders::make::read_folder_record;
use folders::FolderSetup;
use gitio::Git;
use wuji_api::{GitRefs, GitRepo, LogOps};
use wuji_types::{FolderKind, Oid, OpPhase, OpRecord, SweepEstimate};
use testkit::{raw_git, RawGitOpts, TestRepo};
use std::time::Duration;

const ACTOR: &str = "harness";
const TRY_PREFIX: &str = "refs/heads/try/core/task/";

struct Fixture {
    repo: TestRepo,
    /// The children's TMPDIR, TMP and TEMP, outside the repository so ccvcslib's git-slots folder never lands in it.
    tmp: OwnDir,
    git: Git,
    common: PathBuf,
    request: PathBuf,
    request_tip: Oid,
    dir: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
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
        folders::make_request_folder_waiting(&setup(&git, &request), &log, "core", "task",
            &["src/a".into(), "Cargo.toml".into()], wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
        let request_tip = git.read_ref("refs/heads/req/core/task").unwrap().unwrap();
        let dir = repo.path.join("tries");
        Self { repo, tmp: OwnDir::new(), git, common, request, request_tip, dir }
    }

    /// `ccwuji --actor harness --json folder <words>`, run in `cwd`.
    fn folder(&self, cwd: &Path, words: &[&str]) -> Output {
        command(&self.repo.path, &self.tmp.0, cwd)
            .args(["--actor", ACTOR, "--json", "folder"]).args(words).output().unwrap()
    }

    fn dir_arg(&self) -> &str {
        self.dir.to_str().unwrap()
    }

    /// Nothing of an attempt exists: no directory, no try branch, no op since `before`.
    fn assert_nothing_made(&self, before: usize, out: &str) {
        assert!(!self.dir.exists(), "{out}");
        assert!(self.git.list_refs(TRY_PREFIX).unwrap().is_empty(), "{out}");
        assert_eq!(ops(&self.common).len(), before, "{out}");
    }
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
        .env("CODETEAM_SESSION", "folder-attempts-test").stdin(Stdio::null());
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

/// Every file under `dir` (its `.git` file left out), relative, '/'-separated on every platform, sorted.
fn files(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|name| name == ".git") {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else {
                found.push(path.strip_prefix(dir).unwrap().components().map(|c| c.as_os_str().to_str().unwrap()).collect::<Vec<_>>().join("/"));
            }
        }
    }
    found.sort();
    found
}

fn ops(common: &Path) -> Vec<OpRecord> {
    oplog::read_op_log_in(oplog_files::Files::at(common).store()).unwrap().records
}

#[test]
fn attempts_report_checkout_failure_before_later_make_refusal() {
    let fx = Fixture::new();
    fs::create_dir(&fx.dir).unwrap();
    fs::write(fx.dir.join("try-3"), b"in the way").unwrap();
    let holder = wuji_types::LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "test-held".into(), since: 1 };
    let lock = oplog::acquire_lock_in(oplog_files::Files::at(&fx.common).store(), &wuji_types::LockName::Folder("try-1".into()), &holder).unwrap();
    let out = command(&fx.repo.path, &fx.tmp.0, &fx.request)
        .env("WUJI_FOLDERS_WAIT_SECS", "0")
        .args(["--actor", ACTOR, "--json", "folder", "attempts", "3", fx.dir_arg()]).output().unwrap();
    oplog::release_lock_in(oplog_files::Files::of_lock(&lock.path).store(), &lock).unwrap();
    let report = crate::json::check(out, "folder", 3, "refused");
    let lines = report.strings("lines");
    assert_eq!(lines[0], format!("made 2 of 3 attempt folders under {} before the stop; they stand", fx.dir.display()));
    assert!(lines[1].starts_with(&format!("the attempt folder {} was made, but its checkout failed: ", fx.dir.join("try-1").display())), "{lines:?}");
    assert!(lines[1].contains(&format!("{}", holder.pid)), "{lines:?}");
    assert_eq!(lines[2], format!("{} is in the way and is not a Wuji folder: exists and is not a worktree", fx.dir.join("try-3").display()));
    assert_eq!(lines.len(), 3);
    assert_eq!(report.number("made"), 2);
}

#[test]
fn attempts_are_made_at_dir_try_k_on_try_branches_at_the_request_tip() {
    let fx = Fixture::new();
    let before = ops(&fx.common).len();
    let made = fx.folder(&fx.request, &["attempts", "2", fx.dir_arg()]);
    let out = text(&made);
    assert_eq!(made.status.code(), Some(0), "{out}");
    assert_eq!(member(&made, "outcome"), "made", "{out}");
    let next = member(&made, "next");
    assert_eq!(
        next,
        "start one agent in each attempt folder; then ccwuji folder keep <k> --actor <name> or ccwuji folder drop \
         --actor <name> in the request's folder",
        "{out}"
    );
    assert_harness_next(&next);
    for k in 1..=2u32 {
        let folder = fx.dir.join(format!("try-{k}"));
        assert!(folder.exists(), "try-{k}: {out}");
        assert_eq!(files(&folder), ["Cargo.toml", "src/a/a.txt"], "try-{k}: {out}");
        let record = read_folder_record(&System, &fx.git.git_dir(&folder).unwrap()).unwrap().unwrap();
        assert_eq!(record.kind, FolderKind::Attempt(k), "{out}");
        assert_eq!(record.zone, "core");
        assert_eq!(record.request.as_deref(), Some("task"));
        assert_eq!(record.base, fx.request_tip);
        let branch = format!("{TRY_PREFIX}{k}");
        assert_eq!(fx.git.read_ref(&branch).unwrap(), Some(fx.request_tip.clone()), "{branch}: {out}");
    }
    assert!(!fx.dir.join("try-3").exists(), "{out}");
    let all = ops(&fx.common);
    let logged = &all[before..];
    let done = logged.iter().filter(|r| r.kind == "folder-branch" && r.phase == OpPhase::Done).count();
    assert_eq!(done, 2, "{logged:?}\n{out}");
    for record in logged {
        assert_eq!(record.actor, ACTOR, "op {} ({}) logged by another actor: {out}", record.op_id, record.kind);
    }
}

#[test]
fn attempts_run_in_a_zone_folder_are_refused_and_make_nothing() {
    let fx = Fixture::new();
    let zone = fx.repo.path.join("zone-folder");
    let files = oplog_files::Files::at(&fx.common);
    let log = oplog::Log::new(&fx.git, files.store());
    log.recover().unwrap();
    folders::make_zone_folder_waiting(&setup(&fx.git, &zone), &log, "core", &["src".into(), "Cargo.toml".into()], None,
        wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    let before = ops(&fx.common).len();
    let refused = fx.folder(&zone, &["attempts", "2", fx.dir_arg()]);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    let next = member(&refused, "next");
    assert_eq!(next, "run ccwuji folder attempts <n> <dir> --actor <name> in the request's own folder", "{out}");
    assert_harness_next(&next);
    fx.assert_nothing_made(before, &out);
}

#[test]
fn zero_attempts_is_a_usage_error_and_makes_nothing() {
    let fx = Fixture::new();
    let before = ops(&fx.common).len();
    let refused = fx.folder(&fx.request, &["attempts", "0", fx.dir_arg()]);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(2), "{out}");
    assert_eq!(member(&refused, "outcome"), "usage", "{out}");
    assert_eq!(member(&refused, "next"), FOLDER_USAGE, "{out}");
    fx.assert_nothing_made(before, &out);
}

#[test]
fn a_relative_dir_run_from_a_subfolder_is_taken_from_the_request_folder() {
    let fx = Fixture::new();
    let subfolder = fx.request.join("src/a");
    let made = fx.folder(&subfolder, &["attempts", "2", "../outside"]);
    let out = text(&made);
    assert_eq!(made.status.code(), Some(0), "{out}");
    assert_eq!(member(&made, "outcome"), "made", "{out}");
    // `../outside` from the request folder is the request folder's parent, the repository's top here.
    for k in 1..=2u32 {
        let folder = fx.repo.path.join(format!("outside/try-{k}"));
        assert_eq!(files(&folder), ["Cargo.toml", "src/a/a.txt"], "try-{k}: {out}");
    }
    assert!(!fx.request.join("src/outside").exists(), "{out}");
    assert!(!subfolder.join("outside").exists(), "{out}");
}

#[test]
fn a_relative_dir_that_normalizes_inside_the_request_folder_is_a_usage_error() {
    let fx = Fixture::new();
    let subfolder = fx.request.join("src/a");
    let before = ops(&fx.common).len();
    let refused = fx.folder(&subfolder, &["attempts", "2", "sub/../tries"]);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(2), "{out}");
    assert_eq!(member(&refused, "outcome"), "usage", "{out}");
    assert!(!fx.request.join("tries").exists(), "{out}");
    assert!(!subfolder.join("tries").exists(), "{out}");
    fx.assert_nothing_made(before, &out);
}
