use crate::support::folder_log;
use crate::support::{run, setup, Fixture};
use folders::plan::attempt_path;
use folders::{make_attempts_waiting, make_request_folder_waiting, FolderError, FolderRecord};
use crate::FOLDERS_WAIT;
use gitio::Git;
use std::{fs, path::{Path, PathBuf}};

pub fn trysnap_ref(k: u32) -> String { format!("refs/wuji/trysnap/red/one/{k}") }

pub fn make(f: &Fixture, dir: &Path, n: u32) -> Result<Vec<FolderRecord>, FolderError> {
    make_attempts_waiting(&setup(&f.git, dir), folder_log!(f), "red", "one", &["kit/zone".into()], n, FOLDERS_WAIT)
        .map_err(|stopped| {
            stopped.refusal.or_else(|| stopped.checkouts.into_iter().next().map(|(_, error)| error))
                .expect("a stop carries a refusal or a checkout failure")
        })
}

pub struct Attempts { pub f: Fixture, pub request: PathBuf, pub dir: PathBuf }
impl Attempts {
    pub fn new() -> Self {
        let f = Fixture::new();
        run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
        let root = gitio::git_path(&fs::canonicalize(&f.repo.path).unwrap());
        let request = root.join("request");
        make_request_folder_waiting(&setup(&f.git, &request), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        Self { f, request, dir: root.join("attempts") }
    }
    pub fn with(n: u32) -> Self { let a = Self::new(); a.make(n).unwrap(); a }
    pub fn make(&self, n: u32) -> Result<Vec<FolderRecord>, FolderError> { make(&self.f, &self.dir, n) }
    pub fn folder(&self, k: u32) -> PathBuf { attempt_path(&self.dir, k) }
    pub fn trysnaps(&self, n: u32) {
        for k in 1..=n { run(&self.f.git, &["update-ref", &trysnap_ref(k), self.f.head.as_str()]); }
    }
}

pub fn worktrees(git: &Git) -> Vec<(PathBuf, Option<String>)> {
    git.worktree_list().unwrap().into_iter().map(|w| (w.path, w.branch)).collect()
}
