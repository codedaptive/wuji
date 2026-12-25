// codechi:test rit
use wuji_system::System;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::support::{oid, stdin, Config, OwnDir, ZoneConfig, with_store, write_fixture_config, CHILD_ENV, FOLDER_USAGE};
use folders::make::read_folder_record;
use gitio::Git;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo};
use wuji_types::{FolderKind, FolderRecord, LockName, LockRecord, Oid, OpRecord};
use testkit::{raw_git, RawGitOpts, TestRepo};

const ACTOR: &str = "harness";

struct Fixture {
    repo: TestRepo,
    /// The children's TMPDIR, TMP and TEMP, outside the repository so ccvcslib's git-slots folder never lands in it.
    tmp: OwnDir,
    git: Git,
    common: PathBuf,
    base: Oid,
    path: PathBuf,
}

impl Fixture {
    /// A commit holding Cargo.toml, src/a/a.txt and src/b/b.txt; zone core owns src/a, Cargo.toml is the root file.
    /// With `zone_branch`, zone/core exists at the commit.
    fn new(zone_branch: bool) -> Self {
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
        if zone_branch {
            raw_git(&repo.path, &["branch", "zone/core", base.as_str()], &RawGitOpts::default());
        }
        let common = git.common_dir().unwrap();
        write_fixture_config(git.repo(), &Config {
            origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
            zones: BTreeMap::from([("core".into(), ZoneConfig { paths: vec!["src/a".into()] })]),
            root_files: vec!["Cargo.toml".into()], build_dirs: vec![], cap_bytes: wuji_types::DEFAULT_SIZE_CAP,
            floor_bytes: 0, formatter: None,
        }).unwrap();
        let path = repo.path.join("zone-folder");
        Self { repo, tmp: OwnDir::new(), git, common, base, path }
    }

    /// `ccwuji --json [--actor harness] folder <words>`, run in the repository's main checkout.
    fn folder(&self, actor: bool, words: &[&str]) -> Output {
        let mut command = command(&self.repo.path, &self.tmp.0, &self.repo.path);
        if actor {
            command.args(["--actor", ACTOR]);
        }
        command.args(["--json", "folder"]).args(words).output().unwrap()
    }

    fn path_arg(&self) -> &str {
        self.path.to_str().unwrap()
    }

    fn record(&self) -> FolderRecord {
        read_folder_record(&System, &self.git.git_dir(&self.path).unwrap()).unwrap().unwrap()
    }

    fn worktrees(&self) -> usize {
        self.git.worktree_list().unwrap().len()
    }
}

fn command(root: &Path, tmp: &Path, cwd: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    command.current_dir(cwd).env_clear().envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root).env("TMPDIR", tmp)
        .env("TMP", tmp).env("TEMP", tmp)
        .env("CODETEAM_SESSION", "folder-zone-test").stdin(Stdio::null());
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
                found.push(
                    path.strip_prefix(dir).unwrap().components().map(|c| c.as_os_str().to_str().unwrap())
                        .collect::<Vec<_>>().join("/"),
                );
            }
        }
    }
    found.sort();
    found
}

fn ops(common: &Path) -> Vec<OpRecord> {
    with_store(common, oplog::read_op_log_in).unwrap().records
}

fn assert_ops_by_actor(records: &[OpRecord], out: &str) {
    for record in records {
        assert_eq!(record.actor, ACTOR, "op {} ({}) logged by another actor: {out}", record.op_id, record.kind);
    }
}

#[test]
fn zone_folder_holds_only_the_zone_paths_and_root_files_and_a_repeat_finishes() {
    let fx = Fixture::new(true);
    let before = ops(&fx.common).len();
    let made = fx.folder(true, &["zone", "core", fx.path_arg()]);
    let out = text(&made);
    assert_eq!(made.status.code(), Some(0), "{out}");
    assert_eq!(member(&made, "outcome"), "made", "{out}");
    let next = member(&made, "next");
    assert!(next.starts_with("make request folders with ccwuji folder request "), "{out}");
    assert!(next.contains("--paths"), "{out}");
    assert_harness_next(&next);
    assert_eq!(files(&fx.path), ["Cargo.toml", "src/a/a.txt"], "{out}");
    let record = fx.record();
    assert_eq!(record.kind, FolderKind::Zone, "{out}");
    assert_eq!(record.zone, "core");
    assert_eq!(record.request, None);
    assert_eq!(record.base, fx.base);
    assert_eq!(record.work_order_paths, ["Cargo.toml", "src/a"]);
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), Some(fx.base.clone()));
    assert_ops_by_actor(&ops(&fx.common)[before..], &out);

    let repeated = fx.folder(true, &["zone", "core", fx.path_arg()]);
    let out = text(&repeated);
    assert_eq!(repeated.status.code(), Some(0), "repeat: {out}");
    assert_eq!(fx.record(), record, "repeat: {out}");
    assert_eq!(files(&fx.path), ["Cargo.toml", "src/a/a.txt"], "repeat: {out}");
    assert_ops_by_actor(&ops(&fx.common)[before..], &out);
}

#[test]
fn a_zone_not_in_the_config_is_refused_and_makes_nothing() {
    let fx = Fixture::new(true);
    let before = ops(&fx.common).len();
    let worktrees = fx.worktrees();
    let refused = fx.folder(true, &["zone", "web", fx.path_arg()]);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_eq!(member(&refused, "outcome"), "refused", "{out}");
    let next = member(&refused, "next");
    assert!(next.starts_with("ccwuji zone set web="), "{out}");
    assert!(next.contains(" --add --actor <name>"), "{out}");
    assert_harness_next(&next);
    assert!(!fx.path.exists(), "{out}");
    assert_eq!(fx.git.read_ref("refs/heads/zone/web").unwrap(), None, "{out}");
    assert_eq!(fx.worktrees(), worktrees, "{out}");
    assert_eq!(ops(&fx.common).len(), before, "{out}");
}

#[test]
fn without_an_actor_it_is_a_usage_error_and_makes_nothing() {
    let fx = Fixture::new(true);
    let worktrees = fx.worktrees();
    let refused = fx.folder(false, &["zone", "core", fx.path_arg()]);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(2), "{out}");
    assert_eq!(member(&refused, "outcome"), "usage", "{out}");
    assert_eq!(member(&refused, "next"), FOLDER_USAGE, "{out}");
    assert!(!fx.path.exists(), "{out}");
    assert_eq!(fx.worktrees(), worktrees, "{out}");
}

#[test]
fn start_on_a_new_zone_makes_its_branch_at_the_commit_by_an_op_of_the_actor() {
    let fx = Fixture::new(false);
    let before = ops(&fx.common).len();
    let made = fx.folder(true, &["zone", "core", fx.path_arg(), "--start", "main"]);
    let out = text(&made);
    assert_eq!(made.status.code(), Some(0), "{out}");
    assert_eq!(member(&made, "outcome"), "made", "{out}");
    assert_harness_next(&member(&made, "next"));
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), Some(fx.base.clone()), "{out}");
    assert_eq!(files(&fx.path), ["Cargo.toml", "src/a/a.txt"], "{out}");
    assert_eq!(fx.record().base, fx.base, "{out}");
    let all = ops(&fx.common);
    let logged = &all[before..];
    assert!(
        logged.iter().any(|r| r.kind == "folder-branch"
            && r.moves.iter().any(|m| m.refname == "refs/heads/zone/core" && m.new == fx.base)),
        "no folder-branch op made zone/core: {logged:?}\n{out}"
    );
    assert_ops_by_actor(logged, &out);
}

#[test]
fn precheck_scope_a_bare_zone_starts_at_the_origin_tip_not_the_callers_detached_head() {
    let fx = Fixture::new(false);
    raw_git(fx.git.repo(), &["checkout", "--detach", "-q", fx.base.as_str()], &RawGitOpts::default());
    let tree = fx.git.commit_info(&fx.base).unwrap().tree;
    let origin = oid(
        &raw_git(fx.git.repo(), &["commit-tree", tree.as_str(), "-p", fx.base.as_str()], &stdin(b"new origin tip\n"))
            .stdout,
    );
    raw_git(fx.git.repo(), &["update-ref", "refs/heads/main", origin.as_str()], &RawGitOpts::default());
    assert_ne!(origin, fx.base); assert_eq!(fx.git.rev_parse("HEAD").unwrap(), Some(fx.base.clone()));
    let before = ops(&fx.common).len();
    let made = fx.folder(true, &["zone", "core", fx.path_arg()]); let out = text(&made);
    assert_eq!(made.status.code(), Some(0), "{out}"); assert_eq!(member(&made, "outcome"), "made");
    assert_harness_next(&member(&made, "next"));
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), Some(origin.clone()));
    assert_eq!(fx.record().base, origin); assert_eq!(files(&fx.path), ["Cargo.toml", "src/a/a.txt"]);
    let all = ops(&fx.common); let added = &all[before..]; assert_ops_by_actor(added, &out);
    assert!(added.iter().any(|r| r.kind == "folder-branch" && r.phase == wuji_types::OpPhase::Done
        && r.moves.iter().any(|m| m.refname == "refs/heads/zone/core" && m.old.is_none() && m.new == origin)));
}

#[test]
fn precheck_scope_a_bare_zone_without_an_origin_or_zone_branch_refuses_naming_start_and_makes_nothing() {
    let fx = Fixture::new(false);
    raw_git(fx.git.repo(), &["update-ref", "-d", "refs/heads/main"], &RawGitOpts::default());
    assert_eq!(fx.git.read_ref("refs/heads/main").unwrap(), None);
    let before = ops(&fx.common); let worktrees = fx.worktrees();
    let refused = fx.folder(true, &["zone", "core", fx.path_arg()]); let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}"); assert_eq!(member(&refused, "outcome"), "refused");
    let next = member(&refused, "next"); assert!(next.contains("--start"), "{out}"); assert_harness_next(&next);
    assert!(!fx.path.exists()); assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), None);
    assert_eq!(fx.git.read_ref("refs/heads/main").unwrap(), None);
    assert_eq!(fx.worktrees(), worktrees); assert_eq!(ops(&fx.common), before);
    let plain = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["--actor", ACTOR, "folder", "zone", "core", fx.path_arg()]).output().unwrap();
    assert_eq!(plain.status.code(), Some(3), "{}", text(&plain));
    assert_eq!(member(&refused, "owner"), "the zone's coordinator", "{out}");
    assert!(
        String::from_utf8_lossy(&plain.stdout).lines().any(|line| line == "owner: the zone's coordinator"),
        "{}",
        text(&plain)
    );
}

#[test]
fn a_start_that_names_no_commit_is_refused_and_makes_nothing() {
    let fx = Fixture::new(false);
    let before = ops(&fx.common).len();
    let worktrees = fx.worktrees();
    let refused = fx.folder(true, &["zone", "core", fx.path_arg(), "--start", "no-such-commit"]);
    let out = text(&refused);
    assert_eq!(refused.status.code(), Some(3), "{out}");
    assert_harness_next(&member(&refused, "next"));
    assert!(!fx.path.exists(), "{out}");
    assert_eq!(fx.git.read_ref("refs/heads/zone/core").unwrap(), None, "{out}");
    assert_eq!(fx.worktrees(), worktrees, "{out}");
    assert_eq!(ops(&fx.common).len(), before, "{out}");
}

#[test]
fn restart_keeps_two_unpublished_commits_and_the_next_request_starts_on_main() {
    let fx = Fixture::new(true);
    let made = fx.folder(true, &["zone", "core", fx.path_arg()]);
    assert!(made.status.success(), "{}", text(&made));
    for change in ["one", "two"] {
        fs::write(fx.path.join("src/a/a.txt"), change).unwrap();
        let committed = command(&fx.repo.path, &fx.tmp.0, &fx.path)
            .args(["commit-files", "src/a/a.txt", "--message", change, "--actor", ACTOR]).output().unwrap();
        assert!(committed.status.success(), "{}", text(&committed));
    }
    let old_op = ops(&fx.common).last().unwrap().op_id.clone();
    let branch = "refs/heads/zone/core";
    let old = fx.git.read_ref(branch).unwrap().unwrap();
    fs::write(fx.repo.path.join("Cargo.toml"), "# rebuilt\n").unwrap();
    raw_git(&fx.repo.path, &["commit", "-qam", "rebuilt main"], &RawGitOpts::default());
    let main = fx.git.read_ref("refs/heads/main").unwrap().unwrap();
    assert!(!fx.git.is_ancestor(&old, &main).unwrap());

    let config = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["init", "--replace", "--actor", ACTOR, "--origin", "main", "--integration", "integration",
               "--remote", "origin", "--zone", "core=src/a,src/b", "--root-file", "Cargo.toml",
               "--floor-bytes", "0", "--require-none"]).output().unwrap();
    assert!(config.status.success(), "{}", text(&config));
    let before = ops(&fx.common);
    let record = fx.record();
    let restart = || fx.folder(true, &["restart", "core", "--start", "main", "--key", "restart-core"]);
    let refused = fx.folder(true, &["restart", "core", "--start", old.as_str()]);
    assert_eq!(refused.status.code(), Some(3), "{}", text(&refused));
    let local = fx.path.join("local");
    fs::write(&local, b"unsaved").unwrap();
    let refused = restart();
    assert_eq!(refused.status.code(), Some(3), "{}", text(&refused));
    assert_eq!(fs::read(&local).unwrap(), b"unsaved");
    fs::remove_file(local).unwrap();
    assert_eq!(fx.record(), record);
    assert_eq!(ops(&fx.common), before);
    assert_eq!(fx.git.read_ref(branch).unwrap(), Some(old.clone()));
    assert!(fx.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());

    let done = restart();
    assert!(done.status.success(), "{}", text(&done));
    assert_eq!(member(&done, "outcome"), "restarted");
    assert_eq!(member(&done, "next"), "ccwuji status");
    assert_eq!(member(&done, "old_tip"), old.as_str());
    assert_eq!(member(&done, "new_base"), main.as_str());
    let kept = format!("refs/wuji/dropped/zone/core/{}", member(&done, "op_id"));
    assert_eq!(member(&done, "kept_ref"), kept);
    assert_eq!(fx.git.read_ref(&kept).unwrap(), Some(old.clone()));
    assert_eq!(fx.git.head(&fx.path).unwrap(), (Some(branch.into()), Some(main.clone())));
    assert_eq!(fx.record().base, main);
    assert_eq!(files(&fx.path), ["Cargo.toml", "src/a/a.txt", "src/b/b.txt"]);
    assert_eq!(fx.record().work_order_paths, ["Cargo.toml", "src/a", "src/b"]);
    assert_eq!(fs::read(fx.path.join("Cargo.toml")).unwrap(), b"# rebuilt\n");
    assert_eq!(fs::read(fx.path.join("src/a/a.txt")).unwrap(), b"a\n");
    assert_eq!(
        folders::folder_unsaved(&fx.git, &wuji_system::System, &fx.path, None).unwrap(),
        wuji_types::UnsavedOrSkipped::Counts(wuji_types::UnsavedCounts::default()),
    );
    let logged = ops(&fx.common);
    let added = &logged[before.len()..];
    assert_eq!(added.len(), 2);
    assert_eq!(added[0].phase, wuji_types::OpPhase::Intent);
    assert_eq!(added[1].phase, wuji_types::OpPhase::Done);
    assert_eq!(added[1].op_id, member(&done, "op_id"));
    assert_eq!(added[1].moves.len(), 2);
    assert_eq!(added[1].key, "restart-core");
    assert_ops_by_actor(added, &text(&done));
    assert_eq!(member(&restart(), "kept_ref"), kept);
    let plain = command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["folder", "restart", "core", "--start", "main", "--actor", ACTOR]).output().unwrap();
    assert!(plain.status.success(), "{}", text(&plain));
    let answer = String::from_utf8(plain.stdout).unwrap();
    assert!(answer.contains(&kept) && answer.contains(old.as_str()) && answer.contains(main.as_str()), "{answer}");
    assert_eq!(answer.lines().last(), Some("next: ccwuji status"));
    assert_eq!(ops(&fx.common), logged);

    let path = fx.repo.path.join("new-request");
    let cut = fx.folder(true, &["request", "core", "fresh", path.to_str().unwrap(), "--paths", "src/a"]);
    assert!(cut.status.success(), "{}", text(&cut));
    let request = read_folder_record(&System, &fx.git.git_dir(&path).unwrap()).unwrap().unwrap();
    assert_eq!(request.base, main);
    assert_eq!(fx.git.head(&path).unwrap().1, Some(main.clone()));
    let before = ops(&fx.common);
    let refused = fx.folder(true, &["restart", "core", "--start", fx.base.as_str()]);
    assert_eq!(refused.status.code(), Some(3), "{}", text(&refused));
    assert!(text(&refused).contains("open request"), "{}", text(&refused));
    assert_eq!(ops(&fx.common), before);
    assert_eq!(fx.git.read_ref(branch).unwrap(), Some(main.clone()));

    let removed = fx.folder(true, &["remove", path.to_str().unwrap()]);
    assert!(removed.status.success(), "{}", text(&removed));
    let restore = |op: &str| command(&fx.repo.path, &fx.tmp.0, &fx.repo.path)
        .args(["restore", op, branch, "--actor", ACTOR]).output().unwrap();
    let back = restore(&old_op);
    assert!(back.status.success(), "{}", text(&back));
    assert_eq!(fx.git.head(&fx.path).unwrap().1, Some(old.clone()));
    assert_eq!(fs::read(fx.path.join("src/a/a.txt")).unwrap(), b"two");
    let forward = restore(&member(&done, "op_id"));
    assert!(forward.status.success(), "{}", text(&forward));
    assert_eq!(fx.git.head(&fx.path).unwrap().1, Some(main));
    assert_eq!(fx.git.read_ref(&kept).unwrap(), Some(old));
    assert_eq!(
        folders::folder_unsaved(&fx.git, &wuji_system::System, &fx.path, None).unwrap(),
        wuji_types::UnsavedOrSkipped::Counts(wuji_types::UnsavedCounts::default()),
    );
}

#[test]
fn restart_with_the_join_lock_held_by_a_live_pid_is_busy_and_changes_nothing() {
    let fx = Fixture::new(true);
    let made = fx.folder(true, &["zone", "core", fx.path_arg()]);
    assert!(made.status.success(), "{}", text(&made));
    fs::write(fx.path.join("src/a/a.txt"), "zone work\n").unwrap();
    let committed = command(&fx.repo.path, &fx.tmp.0, &fx.path)
        .args(["commit-files", "src/a/a.txt", "--message", "zone work", "--actor", ACTOR]).output().unwrap();
    assert!(committed.status.success(), "{}", text(&committed));
    fs::write(fx.repo.path.join("Cargo.toml"), "# rebuilt\n").unwrap();
    raw_git(&fx.repo.path, &["commit", "-qam", "rebuilt main"], &RawGitOpts::default());
    let branch = "refs/heads/zone/core";
    let old = fx.git.read_ref(branch).unwrap();
    assert_ne!(old, fx.git.read_ref("refs/heads/main").unwrap());
    let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "restart-live-holder".into(), since: 456 };
    crate::support::join_wait(&fx.common, 0);
    let held = with_store(&fx.common, |store| {
        oplog::acquire_lock_in(store, &LockName::Join("core".into()), &holder)
    }).unwrap();
    let record = fx.record();
    let before_files = files(&fx.path);
    let head = fx.git.head(&fx.path).unwrap();
    let before_ops = ops(&fx.common);
    assert!(fx.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
    let out = fx.folder(true, &["restart", "core", "--start", "main"]);
    let report = crate::json::check(out, "folder", 4, "busy");
    assert_eq!(report.number("holder_pid"), u64::from(holder.pid));
    assert_eq!(report.number("since"), 456);
    assert_eq!(report.text("holder_key"), "restart-live-holder");
    assert_eq!(fx.git.read_ref(branch).unwrap(), old);
    assert!(fx.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
    assert_eq!(fx.record(), record);
    assert_eq!(files(&fx.path), before_files);
    assert_eq!(fx.git.head(&fx.path).unwrap(), head);
    assert_eq!(ops(&fx.common), before_ops);
    oplog::release_lock_in(oplog_files::Files::of_lock(&held.path).store(), &held).unwrap();
}
