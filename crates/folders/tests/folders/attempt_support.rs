use super::maintenance_support::{caller, records, refs, removed_finished, ACTOR, ORIGIN};
use crate::support::{commit, folder_log, set_ref, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::plan::attempt_path;
use folders::{make_attempts_waiting, make_request_folder_waiting, FolderError, FolderRecord};
use git_memory::GitMemory;
use std::{collections::BTreeMap, path::{Path, PathBuf}};
use wuji_api::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{Oid, OpRecord, Person};

pub const REQ_REF: &str = "refs/heads/req/red/one";

pub fn try_ref(k: u32) -> String { format!("refs/heads/try/red/one/{k}") }
pub fn trysnap_ref(k: u32) -> String { format!("refs/wuji/trysnap/red/one/{k}") }

pub fn make(f: &Fixture, dir: &Path, n: u32) -> Result<Vec<FolderRecord>, FolderError> {
    make_attempts_waiting(&setup(f, dir), folder_log!(f), "red", "one", &["kit/zone".into()], n, FOLDERS_WAIT)
        .map_err(|stopped| {
            stopped.refusal.or_else(|| stopped.checkouts.into_iter().next().map(|(_, error)| error))
                .expect("a stop carries a refusal or a checkout failure")
        })
}

pub struct Attempts { pub f: Fixture, pub request: PathBuf, pub dir: PathBuf }
impl Attempts {
    pub fn new() -> Self {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/zone/red", None, &f.head);
        let request = f.top.join("request");
        let dir = f.top.join("attempts");
        make_request_folder_waiting(&setup(&f, &request), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        Self { f, request, dir }
    }
    pub fn with(n: u32) -> Self { let a = Self::new(); a.make(n).unwrap(); a }
    pub fn make(&self, n: u32) -> Result<Vec<FolderRecord>, FolderError> { make(&self.f, &self.dir, n) }
    pub fn folder(&self, k: u32) -> PathBuf { attempt_path(&self.dir, k) }
    pub fn local(&self, k: u32) -> GitMemory { self.f.git.at(&self.folder(k)) }
    pub fn commit_in(&self, k: u32) -> Oid {
        let folder = self.folder(k);
        write(&self.f, &folder, &format!("kit/zone/attempt-{k}"), b"attempt work\n");
        commit(&self.f, &folder, "attempt work")
    }
    pub fn orphan(&self, k: u32) {
        let name = try_ref(k);
        let old = self.f.git.read_ref(&name).unwrap().unwrap();
        set_ref(self.f.git, &name, Some(&old), &Oid::parse(&"0".repeat(40)).unwrap());
    }
    pub fn trysnaps(&self, n: u32) {
        for k in 1..=n { set_ref(self.f.git, &trysnap_ref(k), None, &self.f.head); }
    }
    pub fn trysnap(&self, k: u32, change: bool) -> Oid {
        let local = self.local(k);
        let tip = local.read_ref(&try_ref(k)).unwrap().unwrap();
        let tree = if change {
            write(&self.f, &self.folder(k), &format!("kit/zone/saved-{k}"), b"saved after a change\n");
            local.snapshot_tree_excluding(&tip, &[]).unwrap()
        } else {
            local.tree_of(&tip).unwrap()
        };
        let name = trysnap_ref(k);
        let previous = local.read_ref(&name).unwrap();
        let mut parents = vec![tip];
        parents.extend(previous.iter().cloned());
        let saver = Person {
            name: "Snapshot Saver".into(), email: "saver@example.invalid".into(), date: Some("1700000000 +0000".into()),
        };
        let snap = local.commit_tree(&tree, &parents, "snapshot", Some(&saver), Some(&saver)).unwrap();
        set_ref(&local, &name, previous.as_ref(), &snap);
        snap
    }
    pub fn remake(&self) -> Result<Vec<PathBuf>, folders::RemakeStopped> {
        folders::remake_orphans(self.f.git, folder_log!(self.f), &*self.f.files, "red", "one", ACTOR, FOLDERS_WAIT)
    }
    pub fn keep_set_aside(&self, git: &GitMemory, k: u32, saved: &[(u32, bool)]) -> Result<(Oid, Oid), FolderError> {
        caller(&self.f, || folders::keep_set_aside(git, folder_log!(self.f), &*self.f.files, "red", "one", k, saved, ACTOR, FOLDERS_WAIT)).map(|(before, kept, aside)| {
            assert!(folders::finish_set_aside(&*self.f.files, &aside).is_empty());
            (before, kept)
        })
    }
    pub fn remove_request_set_aside(&self) -> Result<folders::Removed, FolderError> {
        removed_finished(&self.f, caller(&self.f, || {
            folders::remove_set_aside(self.f.git, folder_log!(self.f), &*self.f.files, &self.request, true, &[], None, &|_: &Path| false, ORIGIN, ACTOR, crate::FOLDERS_WAIT)
        }))
    }
    pub fn drop_attempts_set_aside(&self, saved: &[(u32, bool)]) -> Result<Vec<u32>, FolderError> {
        caller(&self.f, || folders::drop_attempts_set_aside(self.f.git, folder_log!(self.f), &*self.f.files, "red", "one", saved, ACTOR, FOLDERS_WAIT))
            .map(|(dropped, aside)| {
                assert!(folders::finish_set_aside(&*self.f.files, &aside).is_empty());
                dropped
            })
    }
    pub fn state(&self) -> State {
        State { refs: refs(self.f.git), worktrees: worktrees(self.f.git), log: records(&self.f) }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct State { pub refs: BTreeMap<String, Oid>, pub worktrees: Vec<(PathBuf, Option<String>)>, pub log: Vec<OpRecord> }

pub fn worktrees(git: &GitMemory) -> Vec<(PathBuf, Option<String>)> {
    git.worktree_list().unwrap().into_iter().map(|w| (w.path, w.branch)).collect()
}
