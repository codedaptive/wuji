use super::maintenance_support::records;
use super::move_support::{caller_move, BRANCH};
use crate::support::{commit_paths, folder_log, set_ref, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::{make_request_folder_waiting, FolderError};
use git_memory::GitMemory;
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{HeldLockError, Oid, OpRecord, StatusPaths};

pub const ZONE: &str = "kit/zone/file";
pub const RESOLVED: &str = "kit/zone/conflict";
pub const KEEP: &str = "kit/zone/keep";
pub const ADDED: &str = "kit/zone/added";

pub struct TreeFixture {
    pub f: Fixture,
    pub folder: PathBuf,
    pub local: GitMemory,
    pub old: Oid,
    pub tree: Oid,
    pub new: Oid,
}

impl TreeFixture {
    pub fn new() -> Self {
        let f = Fixture::new();
        let old = commit_paths(f.git, &f.head, &[(KEEP, Some(b"keep\n"))], "old request tip");
        let resolved = commit_paths(f.git, &old, &[(RESOLVED, Some(b"resolution bytes\n"))], "old tip with the resolution");
        let new = commit_paths(f.git, &resolved, &[
            (ZONE, Some(b"zone change at new\n")), (ADDED, Some(b"added at new\n")),
        ], "new request tip");
        let tree = f.git.tree_of(&resolved).unwrap();
        set_ref(f.git, "refs/heads/zone/red", None, &old);
        let folder = f.top.join("resolved-folder");
        make_request_folder_waiting(&setup(&f, &folder), folder_log!(f), "red", "move", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        let local = f.git.at(&folder);
        assert_eq!(f.git.read_ref(BRANCH).unwrap(), Some(old.clone()));
        assert_eq!(f.files.read(&folder.join(RESOLVED)).unwrap().unwrap(), b"base\n");
        write(&f, &folder, RESOLVED, b"resolution bytes\n");
        Self { f, folder, local, old, tree, new }
    }

    pub fn branch_at_new(&self) { set_ref(self.f.git, BRANCH, Some(&self.old), &self.new); }

    pub fn move_with_tree(&self) -> Result<(), HeldLockError<FolderError>> {
        caller_move(&self.f, &self.folder, &self.old, &self.new, true, Some(&self.tree))
    }

    pub fn index_tree(&self) -> Oid { self.local.index_tree(&self.folder).unwrap() }
    pub fn tree_of(&self, id: &Oid) -> Oid { self.f.git.tree_of(id).unwrap() }
    pub fn read(&self, path: &str) -> Vec<u8> { self.f.files.read(&self.folder.join(path)).unwrap().unwrap() }
    pub fn status(&self) -> StatusPaths { self.local.status_paths(&self.folder).unwrap() }
    pub fn log(&self) -> Vec<OpRecord> { records(&self.f) }
    pub fn branch(&self) -> Option<Oid> { self.f.git.read_ref(BRANCH).unwrap() }
}
