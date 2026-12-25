//! Owned real CLI/Folders/Join/Land/Oplog setup. Reuses the existing isolated Git/process fixture, never a team repo.
use crate::{json::{check, Report}, bisect_backup::fixture::{Harness, NO_RECEIPTS, REQUIRE_NONE}, support::{raw, with_land_log, with_store, write}};
use gitio::Git;
use std::{fs, path::{Path, PathBuf}};
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_system::System;
use wuji_types::{BatchLandAnswer, Oid, Person, PublishAnswer, Squash, ZoneRequests};

pub struct World { pub s: Harness, pub b: PathBuf }
impl World {
    pub fn new() -> Self {
        let f = crate::support::fixture_template("world", Self::fresh);
        Self { b: f.root.join("zone-b"), s: Harness::open(f) }
    }
    fn fresh() -> crate::support::Fixture {
        let s = Harness::open(Harness::fresh());
        let mut config = s.f.init_args.clone();
        config.zones.insert("b".into(), crate::support::ZoneConfig { paths: vec!["src".into(), "sub".into()] });
        s.f.configure(&config);
        let b = s.f.root.join("zone-b");
        s.app(&["folder", "zone", "b", b.to_str().unwrap(), "--start", s.f.base.as_str()], 0, "made");
        s.f
    }
    pub fn git(&self, folder: &Path) -> Git { self.s.git_at(folder) }
    pub fn tip(&self, zone: &str) -> Oid { self.s.f.git.read_ref(&format!("refs/heads/zone/{zone}")).unwrap().unwrap() }
    pub fn request(&self, zone: &str, name: &str) -> PathBuf {
        let path = self.s.f.root.join(format!("request-{zone}-{name}"));
        self.s.app(&["folder", "request", zone, name, path.to_str().unwrap(), "--paths", "src", "sub"], 0, "made");
        path
    }
    pub fn join(&self, folder: &Path, zone: &str, name: &str, edits: &[(&str, &[u8])]) -> Oid {
        for (path, bytes) in edits { write(folder, path, bytes); }
        check(self.s.f.command(folder, &["--json", "join"]).output().unwrap(), "join", 0, "joined");
        let tip = self.s.f.git.read_ref(&format!("refs/heads/req/{zone}/{name}")).unwrap().unwrap();
        assert_eq!(self.tip(zone), tip); tip
    }
    pub fn core(&self, edits: &[(&str, &[u8])]) -> Oid { self.join(&self.s.f.request, "core", "task", edits) }
    pub fn b_join(&self, name: &str, edits: &[(&str, &[u8])]) -> Oid {
        let path = self.request("b", name); self.join(&path, "b", name, edits)
    }
    pub fn lag_join(&self, folder: &Path, zone: &str, name: &str, edits: &[(&str, &[u8])]) -> Oid {
        let zone_folder = if zone == "core" { &self.s.f.zone } else { &self.b };
        let path = zone_folder.join(edits[0].0);
        let original = fs::read(&path).ok();
        write(zone_folder, edits[0].0, b"join move obstruction\n");
        let before = self.folder_state(zone_folder);
        let tip = self.join(folder, zone, name, edits);
        assert_eq!(self.folder_state(zone_folder), before, "the refused join must leave the folder untouched");
        if let Some(bytes) = original { fs::write(path, bytes).unwrap(); } else { fs::remove_file(path).unwrap(); }
        tip
    }
    pub fn lag_core(&self, edits: &[(&str, &[u8])]) -> Oid {
        self.lag_join(&self.s.f.request, "core", "task", edits)
    }
    pub fn lag_b_join(&self, name: &str, edits: &[(&str, &[u8])]) -> Oid {
        let path = self.request("b", name); self.lag_join(&path, "b", name, edits)
    }
    pub fn bridge(&self, partner: &Oid, message: &str) -> Oid {
        let git = &self.s.f.git; let tip = self.tip("b");
        let author = Person { name: "Bridge Author".into(), email: "bridge@example.invalid".into(), date: Some("1700000000 +0930".into()) };
        let made = git.commit_tree(&git.tree_of(&tip).unwrap(), &[tip.clone(), partner.clone()], message, Some(&author), None).unwrap();
        raw(git, &["update-ref", "refs/heads/zone/b", made.as_str(), tip.as_str()]);
        made
    }
    pub fn publish_squash(&self, squash: &Squash) -> Oid {
        self.s.locked(|| with_land_log(&self.s.f.git, |log| {
            let wuji_types::EvidenceChecked::Done(BatchLandAnswer::Landed { integration }) = land::land_batch_checked_settling(&self.s.f.git, log, &join::Join::new(&self.s.f.git, log, &System), &System, &self.s.refs(), squash, "after-publish-setup", Some(&REQUIRE_NONE), &NO_RECEIPTS).unwrap().answer else { panic!("not checked/landed") };
            assert_eq!(land::publish_with_push_judged_recorded(&self.s.f.git, log, None::<(&Git, &oplog::Log<'_, Git>)>, &System, &self.s.refs(), "after-publish-setup", true, false, Some(&REQUIRE_NONE)).unwrap(), wuji_types::PublishJudged::Checked(wuji_types::CheckedPublish::Done(wuji_types::PublishOutcome { answer: PublishAnswer::Published { origin: integration.clone() }, pushed: true })));
            integration
        }))
    }
    pub fn publish(&self) -> (Squash, Oid) {
        let squash = self.s.squash(&self.tip("core")); let origin = self.publish_squash(&squash); (squash, origin)
    }
    pub fn after(&self, exit: i32, outcome: &str) -> Report {
        let r = self.s.app(&["after-publish", "core", "--move", "b"], exit, outcome);
        assert!(!with_store(&self.s.f.common, |store| oplog::lock_path_in(store, &wuji_types::LockName::Land)).unwrap().exists()); r
    }
    pub fn kit_after(&self) {
        let zone = |name: &str| ZoneRequests { zone: name.into(), requests: vec![] };
        self.s.locked(|| with_land_log(&self.s.f.git, |log| land::after_publish_settling(&self.s.f.git, log, &join::Join::new(&self.s.f.git, log, &System), &self.s.refs(), &zone("core"), &[zone("b")], "after-publish-setup", &NO_RECEIPTS)).unwrap());
    }
    pub fn folder_at(&self, folder: &Path, tip: &Oid, files: &[(&str, &[u8])]) {
        assert_eq!(self.s.f.git.index_tree(folder).unwrap(), self.s.f.git.commit_info(tip).unwrap().tree);
        for (path, bytes) in files { assert_eq!(fs::read(folder.join(path)).unwrap(), *bytes, "{path}"); }
        assert_eq!(raw(&self.git(folder), &["status", "--porcelain"]), b"");
    }
    /// All real index entries and file bytes, including untracked obstructions, independently of the moving HEAD.
    pub fn folder_state(&self, folder: &Path) -> (Vec<u8>, Vec<(PathBuf, Vec<u8>)>) {
        fn files(root: &Path, at: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
            for entry in fs::read_dir(at).unwrap() {
                let path = entry.unwrap().path(); if path.file_name().unwrap() == ".git" { continue; }
                if path.is_dir() { files(root, &path, out); } else { out.push((path.strip_prefix(root).unwrap().into(), fs::read(path).unwrap())); }
            }
        }
        let mut bytes = Vec::new(); files(folder, folder, &mut bytes); bytes.sort_by(|a, b| a.0.cmp(&b.0));
        (raw(&self.git(folder), &["ls-files", "--stage", "-z"]), bytes)
    }
    pub fn store(&self) -> Vec<Vec<u8>> {
        vec![raw(&self.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), self.s.f.log().unwrap_or_default(),
            self.s.remote_refs(), raw(&self.s.f.git, &["worktree", "list", "--porcelain"]),
            fs::read(self.s.f.common.join("wuji/landing.json")).unwrap_or_default()]
    }
    pub fn assert_origin(&self, origin: &Oid) {
        assert_eq!(self.s.f.git.read_ref("refs/heads/main").unwrap(), Some(origin.clone()));
        assert_eq!(self.s.f.git.read_ref("refs/heads/integration").unwrap(), Some(origin.clone()));
        assert_eq!(self.s.git_at(&self.s.bare).read_ref("refs/heads/main").unwrap(), Some(origin.clone()));
    }
}
