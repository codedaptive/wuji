use super::maintenance_support::{observe_folder, records, refs, Observed};
use crate::support::{commit_paths, folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::{make_request_folder_waiting, move_folder_with_receipts};
use wuji_types::{FolderError, HeldLockError, LockName, Oid, OpPhase, OpRecord, OpResult, RefMove};
use git_memory::GitMemory;
use std::{collections::BTreeMap, path::{Path, PathBuf}, time::Duration};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo, LogOps};

pub const BRANCH: &str = "refs/heads/req/red/move";
pub const ACTOR: &str = "folder-move-integration-caller";

pub struct MoveFixture {
    pub f: Fixture,
    pub folder: PathBuf,
    pub local: GitMemory,
    pub git_dir: PathBuf,
    pub new: Oid,
}

impl MoveFixture {
    pub fn new() -> Self {
        let f = Fixture::new();
        let new = commit_paths(f.git, &f.head, &[
            ("kit/zone/file", Some(b"moved new bytes\n")),
            ("kit/zone/new", Some(b"new path bytes\n")),
            ("kit/zone/conflict", None),
        ], "target folder tree");
        set_ref(f.git, "refs/heads/zone/red", None, &f.head);
        let folder = f.top.join("moving-folder");
        make_request_folder_waiting(&setup(&f, &folder), folder_log!(f), "red", "move", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        let local = f.git.at(&folder);
        let git_dir = f.git.git_dir(&folder).unwrap();
        assert_eq!(f.files.read(&folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
        assert_eq!(f.files.read(&folder.join("kit/zone/conflict")).unwrap().unwrap(), b"base\n");
        assert!(f.files.entry(&folder.join("kit/zone/new")).unwrap().is_none());
        Self { f, folder, local, git_dir, new }
    }

    pub fn move_saved(&self, saved: bool) -> Result<(), HeldLockError<FolderError>> {
        caller_move(&self.f, &self.folder, &self.f.head, &self.new, saved, None)
    }

    pub fn log(&self) -> Vec<OpRecord> { records(&self.f) }
    pub fn refs(&self) -> BTreeMap<String, Oid> { refs(self.f.git) }

    pub fn assert_moved(&self) {
        assert_eq!(self.f.git.read_ref(BRANCH).unwrap(), Some(self.new.clone()));
        assert_eq!(self.local.index_tree(&self.folder).unwrap(), self.f.git.tree_of(&self.new).unwrap());
        assert_eq!(self.f.files.read(&self.folder.join("kit/zone/file")).unwrap().unwrap(), b"moved new bytes\n");
        assert_eq!(self.f.files.read(&self.folder.join("kit/zone/new")).unwrap().unwrap(), b"new path bytes\n");
        assert!(self.f.files.entry(&self.folder.join("kit/zone/conflict")).unwrap().is_none());
        assert!(self.local.status_paths(&self.folder).unwrap().changed.is_empty());
        assert_eq!(self.f.files.read(&self.f.top.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    }

    pub fn observe(&self) -> Observed { observe_folder(&self.f, &self.folder, &self.git_dir) }
}

pub fn caller_move(f: &Fixture, folder: &Path, old: &Oid, new: &Oid, saved: bool, tree: Option<&Oid>)
    -> Result<(), HeldLockError<FolderError>> {
    f.log.with_lock_waiting(&LockName::Join("red".into()), "move-folder-caller", Duration::ZERO, || {
        f.log.recover().map_err(|stopped| FolderError::Oplog(stopped.error))?;
        move_folder_with_receipts(f.git, folder_log!(f), folder, old, new, saved, ACTOR, tree, &|_| false, FOLDERS_WAIT)
    })
}

pub fn assert_move_op(records: &[OpRecord], old: &Oid, new: &Oid) {
    assert_eq!(records.len(), 2, "one Intent/Done operation, not two moves");
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[0].result, None);
    assert_eq!(records[1].phase, OpPhase::Done);
    assert_eq!(records[1].result, Some(OpResult::Moved));
    assert!(!records[0].op_id.is_empty());
    assert_eq!(records[0].op_id, records[1].op_id);
    for record in records {
        assert_eq!(record.kind, "folder-move");
        assert_eq!(record.actor, ACTOR);
        assert_eq!(record.key, format!("folders:move:{BRANCH}@{old}..{new}"));
        assert_eq!(record.reason, format!("move folder branch {BRANCH} to {new}"));
        assert_eq!(record.moves, vec![RefMove { refname: BRANCH.into(), old: Some(old.clone()), new: new.clone() }]);
    }
}

pub fn assert_step_refused(records: &[OpRecord], old: &Oid, new: &Oid, expected: &str) {
    assert_eq!(records.len(), 2, "one Intent/Failed folder-move operation");
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[0].result, None);
    assert_eq!(records[1].phase, OpPhase::Failed);
    match &records[1].result {
        Some(OpResult::StepRefused { why }) => {
            assert_eq!(why, expected);
            assert!(!why.contains("malformed op data"), "{why}");
        },
        other => panic!("expected step-refused: {other:?}"),
    }
    assert!(!records[0].op_id.is_empty());
    assert_eq!(records[0].op_id, records[1].op_id);
    for record in records {
        assert_eq!(record.kind, "folder-move");
        assert_eq!(record.actor, ACTOR);
        assert_eq!(record.key, format!("folders:move:{BRANCH}@{old}..{new}"));
        assert_eq!(record.reason, format!("move folder branch {BRANCH} to {new}"));
        assert_eq!(record.moves, vec![RefMove { refname: BRANCH.into(), old: Some(old.clone()), new: new.clone() }]);
    }
}
