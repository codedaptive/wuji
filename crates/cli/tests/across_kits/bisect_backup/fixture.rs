//! Disposable real-object setup; reuses the support module's isolated process/Git fixture rather than a fake kit
//! boundary.
use crate::{json::{check, Report}, support::{raw, set_identity, with_land_log, Fixture, ZONE}};
use gitio::Git;
use wuji_api::LogOps;
use std::{fs, path::{Path, PathBuf}, process::Command};
use wuji_api::{GitObjects, GitRepo};
use wuji_system::System;
use wuji_types::{BatchLandAnswer, LandRefs, LockName, Oid, Squash, SquashAnswer};

pub const REQUIRE_NONE: wuji_types::EvidenceRule = wuji_types::EvidenceRule { land: Vec::new(), publish: Vec::new() };
/// The receipt matcher the setup passes: it matches nothing, so nothing settles.
pub const NO_RECEIPTS: wuji_types::Receipts<'static> = wuji_types::Receipts(&|_: &Path| false);
pub struct Harness { pub f: Fixture, pub bare: PathBuf }
impl Harness {
    pub fn new() -> Self {
        Self::open(crate::support::fixture_template("harness", Self::fresh))
    }
    pub(crate) fn open(f: Fixture) -> Self {
        Self { bare: f.root.join("origin.git"), f }
    }
    pub(crate) fn fresh() -> Fixture {
        let f = Fixture::fresh();
        raw(&f.git, &["checkout", "-q", "--detach"]);
        raw(&f.git, &["branch", "integration", f.base.as_str()]);
        let bare = f.root.join("origin.git");
        raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", bare.to_str().unwrap()]);
        raw(&f.git, &["remote", "add", "origin", bare.to_str().unwrap()]);
        raw(&f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
        f
    }
    pub fn command(&self, cwd: &Path, words: &[&str]) -> Command {
        let mut command = self.f.command(cwd, &["--json", "--actor", "bisect-backup"]);
        command.args(words); command
    }
    pub fn run(&self, cwd: &Path, words: &[&str], exit: i32, outcome: &str) -> Report {
        check(self.command(cwd, words).output().unwrap(), words[0], exit, outcome)
    }
    pub fn app(&self, words: &[&str], exit: i32, outcome: &str) -> Report {
        self.run(self.f.git.repo(), words, exit, outcome)
    }
    pub fn git_at(&self, path: &Path) -> Git { Git::new(path) }
    pub fn remote_refs(&self) -> Vec<u8> { raw(&self.git_at(&self.bare), &["for-each-ref", "--format=%(refname) %(objectname)"]) }
    pub fn refs(&self) -> LandRefs { LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() } }
    pub fn locked<T>(&self, act: impl FnOnce() -> T) -> T {
        oplog::Log::new(&self.f.git, oplog_files::Files::at(&self.f.common).store()).with_lock(&LockName::Land, "bisect-backup-setup", || {
            crate::support::with_op_log(&self.f.git, &self.f.common, |log| log.recover()).unwrap(); Ok::<T, std::io::Error>(act())
        }).unwrap()
    }
    pub fn squash(&self, zone_tip: &Oid) -> Squash {
        raw(&self.f.git, &["update-ref", ZONE, zone_tip.as_str()]);
        self.locked(|| {
            let SquashAnswer::Made(squash) = with_land_log(&self.f.git, |log| land::squash_with_commit_hooks_settling(&self.f.git, log, &join::Join::new(&self.f.git, log, &System), &self.refs(), "core", "bisect-backup-setup", None, &NO_RECEIPTS)).unwrap().answer else { panic!("expected squash") };
            squash
        })
    }
    pub fn failing_landing(&self, merge: bool) -> (Squash, Oid) {
        let zone = self.f.commit(&self.f.base, &[("src/file", b"broken\n")], "break the probe\n");
        let squash = self.squash(&zone);
        if merge {
            let origin = self.f.commit(&self.f.base, &[("src/peer", b"still passes\n")], "independent origin work\n");
            raw(&self.f.git, &["update-ref", "refs/heads/main", origin.as_str()]);
            raw(&self.f.git, &["update-ref", "refs/heads/integration", origin.as_str()]);
            raw(&self.f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
        }
        let landed = self.locked(|| with_land_log(&self.f.git, |log| {
            let wuji_types::EvidenceChecked::Done(BatchLandAnswer::Landed { integration }) = land::land_batch_checked_settling(&self.f.git, log, &join::Join::new(&self.f.git, log, &System), &System, &self.refs(), &squash, "bisect-backup-setup", Some(&REQUIRE_NONE), &NO_RECEIPTS).unwrap().answer else { panic!("expected checked landing") };
            assert_eq!(land::publish_with_push_judged_recorded(&self.f.git, log, None::<(&Git, &oplog::Log<'_, Git>)>, &System, &self.refs(), "bisect-backup-setup", true, false, Some(&REQUIRE_NONE)).unwrap(), wuji_types::PublishJudged::Checked(wuji_types::CheckedPublish::Done(wuji_types::PublishOutcome { answer: wuji_types::PublishAnswer::Published { origin: integration.clone() }, pushed: true })));
            integration
        }));
        assert_eq!(self.f.git.commit_info(&landed).unwrap().parents.len(), if merge { 2 } else { 1 });
        (squash, landed)
    }
    pub fn resolved_failing_landing(&self) -> (Oid, Oid, Oid) {
        let zone = self.f.commit(&self.f.base, &[("src/file", b"zone work\n")], "zone work\n");
        let squash = self.squash(&zone);
        let origin = self.f.commit(&self.f.base, &[("src/file", b"origin\n")], "origin work\n");
        raw(&self.f.git, &["update-ref", "refs/heads/main", origin.as_str()]);
        raw(&self.f.git, &["update-ref", "refs/heads/integration", origin.as_str()]);
        raw(&self.f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
        let resolution = self.f.commit(&origin, &[("src/file", b"resolved\n")], "resolution\n");
        let landed = self.locked(|| with_land_log(&self.f.git, |log| {
            let wuji_types::EvidenceChecked::Done(wuji_types::ResolvedLandAnswer::Batch(BatchLandAnswer::Landed { integration })) = land::land_batch_checked_with_resolution(&self.f.git, log, &join::Join::new(&self.f.git, log, &System), &System, &self.refs(), &squash, &resolution, "bisect-backup-setup", Some(&REQUIRE_NONE), &NO_RECEIPTS).unwrap().answer else { panic!("expected resolved landing") };
            assert_eq!(land::publish_with_push_judged_recorded(&self.f.git, log, None::<(&Git, &oplog::Log<'_, Git>)>, &System, &self.refs(), "bisect-backup-setup", true, false, Some(&REQUIRE_NONE)).unwrap(), wuji_types::PublishJudged::Checked(wuji_types::CheckedPublish::Done(wuji_types::PublishOutcome { answer: wuji_types::PublishAnswer::Published { origin: integration.clone() }, pushed: true })));
            integration
        }));
        (origin, resolution, landed)
    }
    pub fn bisect_command(&self, last: &Oid, failed: &Oid, timeout: &str, program: &Path, args: &[&str]) -> Command {
        let mut c = self.command(self.f.git.repo(), &["bisect", last.as_str(), failed.as_str(), "--timeout", timeout, "--", program.to_str().unwrap()]);
        c.args(args); c
    }
    /// Stable observable state; Git's transient probe worktree list must be identical after success or refusal.
    pub fn observe(&self) -> Vec<Vec<u8>> {
        let (refs, index, log, bytes) = self.f.observe();
        vec![refs, index, log.unwrap_or_default(), bytes, self.remote_refs(), raw(&self.f.git, &["worktree", "list", "--porcelain"])]
    }
    pub fn assert_no_probes_left(&self) {
        for entry in fs::read_dir(&self.f.tmp.0).unwrap() {
            let name = entry.unwrap().file_name(); assert!(!name.to_string_lossy().starts_with("wuji-bisect-"), "left a probe folder: {name:?}");
        }
        let common_entries: Vec<_> = fs::read_dir(&self.f.common).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert!(!common_entries.iter().any(|n| n.to_string_lossy().starts_with("BISECT")), "left Git bisect state");
        assert!(!oplog::lock_path_in(oplog_files::Files::at(&self.f.common).store(), &wuji_types::LockName::Land).unwrap().exists());
    }
    pub fn clone_store(&self) -> (PathBuf, Git) {
        let path = self.f.root.join("fresh-clone");
        raw(&self.f.git, &["clone", "-q", "--no-local", self.bare.to_str().unwrap(), path.to_str().unwrap()]);
        set_identity(&path);
        let git = self.git_at(&path); crate::support::write_fixture_config(git.repo(), &self.f.init_args).unwrap();
        (path, git)
    }
}
/// Runs a bisect command, checks its report, and asserts it changed no observable state and left no probe.
pub fn run(s: &Harness, command: &mut Command, exit: i32, outcome: &str) -> Report {
    let before = s.observe(); let r = check(command.output().unwrap(), "bisect", exit, outcome);
    assert_eq!(s.observe(), before, "bisect must not change refs, op log, existing files/indexes or worktree registrations");
    s.assert_no_probes_left(); r
}
