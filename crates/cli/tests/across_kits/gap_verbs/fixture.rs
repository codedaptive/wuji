//! Binary-only setup over the existing disposable two-zone fixture, not a fake kit boundary.
use crate::{json::{self, Report}, support::{fixture_partners::Partners, raw}};
use gitio::Git;
use std::path::{Path, PathBuf};
use wuji_api::{GitFolder, GitObjects};
use wuji_types::Oid;

pub struct GapFixture { pub f: Partners, pub zone: PathBuf, pub peer: PathBuf }
impl GapFixture {
    pub fn new() -> Self {
        let f = Partners::new();
        let zone = f.repo.path.join("core-zone");
        let peer = f.repo.path.join("web-peer");
        let s = Self { f, zone, peer };
        s.harness(&["folder", "zone", "core", s.zone.to_str().unwrap()], 0);
        s
    }
    pub fn harness(&self, words: &[&str], exit: i32) -> Report {
        let mut args = vec!["--json", "--actor", "gap-rit"];
        args.extend_from_slice(words);
        json::read(self.f.command(&self.f.repo.path, &args), words[0], exit)
    }
    pub fn agent(&self, cwd: &Path, words: &[&str]) -> Report {
        let mut args = vec!["--json"];
        args.extend_from_slice(words);
        json::read(self.f.command(cwd, &args), words[0], 0)
    }
    pub fn cut(&self, extra: &[&str]) {
        json::check(self.f.cut(extra), "folder", 0, "made");
    }
    pub fn open_peer(&self) -> Oid {
        self.harness(&["folder", "request", "web", "peer", self.peer.to_str().unwrap(), "--paths", "web"], 0);
        crate::support::write(&self.peer, "web/w.txt", b"open partner work\n");
        self.agent(&self.peer, &["save", "Partner work"]);
        self.f.tip("refs/heads/req/web/peer")
    }
    pub fn bytes(&self, tip: &Oid, path: &str) -> Vec<u8> {
        raw(&self.f.git, &["show", &format!("{tip}:{path}")])
    }
    pub fn index_at(&self, path: &Path, tip: &Oid) {
        assert_eq!(self.f.git.index_tree(path).unwrap(), self.f.git.commit_info(tip).unwrap().tree);
    }
    pub fn cone(&self, path: &Path) -> Vec<u8> {
        raw(&Git::new(path), &["sparse-checkout", "list"])
    }
}
