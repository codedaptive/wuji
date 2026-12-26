use crate::support::{commit_paths, folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::{make_checkout_folder_waiting, make_request_folder_waiting};
use wuji_types::{
    FolderError, HeldLockError, LockName, Oid, OpPhase, OpRecord, OpResult, ProtectedRef, RefMove, Worktree,
};
use git_memory::GitMemory;
use std::{collections::BTreeMap, path::{Path, PathBuf}, time::Duration};
use system_memory::Node;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo, LogOps};

pub const ACTOR: &str = "folders-maintenance-integration-caller";
pub const BRANCH: &str = "refs/heads/req/red/one";
pub const ORIGIN: &str = "refs/heads/trunk";
pub const SNAP: &str = "refs/wuji/snap/red/one";

pub fn checkout_on(f: &Fixture, branch: &str) -> PathBuf {
    set_ref(f.git, "refs/heads/topic", None, &f.head);
    let path = f.top.join("checkout");
    make_checkout_folder_waiting(
        &setup(f, &path), folder_log!(f), "refs/heads/topic", branch, &["kit/zone".into()], &f.head, FOLDERS_WAIT,
    ).unwrap();
    path
}

pub fn nested_request(f: &Fixture) -> (PathBuf, PathBuf) {
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let parent = f.top.join("restricted-parent");
    f.files.create_dir_all(&parent).unwrap();
    let folder = parent.join("request");
    make_request_folder_waiting(&setup(f, &folder), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    set_ref(f.git, SNAP, None, &f.head);
    (parent, folder)
}

pub struct Removal { pub f: Fixture, pub folder: PathBuf, pub local: GitMemory, pub git_dir: PathBuf }
impl Removal {
    pub fn new() -> Self {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/zone/red", None, &f.head);
        let folder = f.top.join("removable");
        make_request_folder_waiting(&setup(&f, &folder), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        let local = f.git.at(&folder);
        let git_dir = f.git.git_dir(&folder).unwrap();
        Self { f, folder, local, git_dir }
    }
    pub fn remove_set_aside(&self, origin: Option<&str>) -> Result<wuji_types::Removed, FolderError> {
        removed_finished(&self.f, caller(&self.f, || {
            folders::remove_set_aside(self.f.git, folder_log!(self.f), &*self.f.files, &self.folder, true, &[], None, &|_: &Path| false, origin, ACTOR, crate::FOLDERS_WAIT)
        }))
    }
    pub fn snapshot(&self) { set_ref(self.f.git, SNAP, self.f.git.read_ref(SNAP).unwrap().as_ref(), &self.f.head); }
}

pub fn differing_snapshot(m: &Removal) {
    let f = &m.f;
    let snap = commit_paths(f.git, &f.head, &[("kit/zone/file", Some(b"snapshot work\n"))], "snapshot work");
    set_ref(f.git, SNAP, f.git.read_ref(SNAP).unwrap().as_ref(), &snap);
}

pub fn removed_finished(f: &Fixture, answer: Result<(wuji_types::Removed, Vec<wuji_types::SetAside>), FolderError>) -> Result<wuji_types::Removed, FolderError> {
    answer.map(|(removed, aside)| { assert!(folders::finish_set_aside(&*f.files, &aside).is_empty()); removed })
}

pub fn caller<T>(f: &Fixture, work: impl FnOnce() -> Result<T, FolderError>) -> Result<T, FolderError> {
    match f.log.with_lock_waiting(&LockName::Folders, "maintenance-integration", Duration::ZERO, || {
        f.log.recover().map_err(|stopped| FolderError::Oplog(stopped.error))?;
        work()
    }) {
        Ok(value) => Ok(value),
        Err(HeldLockError::Work(error)) => Err(error),
        Err(other) => panic!("unexpected caller-lock failure: {other:?}"),
    }
}

pub fn sweep(f: &Fixture, git: &GitMemory, zones: &[String], extra: &[String], protected: &[ProtectedRef]) -> Result<Vec<String>, FolderError> {
    caller(f, || folders::sweep_refs(git, folder_log!(f), &*f.files, ACTOR, zones, extra, protected, FOLDERS_WAIT)).map(|swept| swept.deleted)
}

pub fn worktree(git: &GitMemory, branch: &str) -> Worktree {
    git.worktree_list().unwrap().into_iter().find(|w| w.branch.as_deref() == Some(branch)).unwrap()
}

pub fn edit_volume(f: &Fixture, record: &Path, volume: u64, replacement: Option<u64>) {
    let text = String::from_utf8(f.files.read(record).unwrap().unwrap()).unwrap();
    let old = format!(",\"volume\":\"{volume}\"");
    assert!(text.contains(&old));
    let new = replacement.map(|v| format!(",\"volume\":\"{v}\"")).unwrap_or_default();
    f.files.write_whole(record, text.replace(&old, &new).as_bytes()).unwrap();
}

pub fn child(f: &Fixture, message: &str) -> Oid {
    let tree = f.git.tree_of(&f.head).unwrap();
    f.git.commit_tree(&tree, std::slice::from_ref(&f.head), message, None, None).unwrap()
}

pub fn refs(git: &GitMemory) -> BTreeMap<String, Oid> {
    git.list_refs("refs/").unwrap().into_iter().map(|(id, name)| (name, id)).collect()
}

pub fn values_from(f: &Fixture, start: usize) -> Vec<Vec<(String, String)>> {
    f.log.read_valued_log().unwrap().records[start..].iter().map(|r| r.values.clone()).collect()
}

pub fn gone_values(listed: &Path, volume: u64) -> Vec<(String, String)> {
    let ancestor = listed.parent().unwrap().display().to_string();
    [("folder.1", listed.display().to_string()), ("folder.1.presence", "gone".to_string()),
     ("folder.1.record_volume", volume.to_string()), ("folder.1.ancestor", ancestor),
     ("folder.1.ancestor_volume", volume.to_string())]
        .into_iter().map(|(name, value)| (name.to_string(), value)).collect()
}

pub fn records(f: &Fixture) -> Vec<OpRecord> { f.log.read_op_log().unwrap().records }

pub fn assert_delete_pair(records: &[OpRecord], kind: &str, names: &[&str], old: &Oid) {
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[0].result, None);
    assert_eq!(records[1].phase, OpPhase::Done);
    assert_eq!(records[1].result, Some(OpResult::Moved));
    assert!(!records[0].op_id.is_empty());
    assert_eq!(records[0].op_id, records[1].op_id);
    let wanted = names.iter().map(|name| RefMove { refname: (*name).into(), old: Some(old.clone()), new: Oid::parse(&"0".repeat(40)).unwrap() }).collect::<Vec<_>>();
    for record in records {
        assert_eq!(record.kind, kind);
        assert_eq!(record.actor, ACTOR);
        assert_eq!(record.moves, wanted);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Observed {
    refs: BTreeMap<String, Oid>,
    index: Oid,
    files: BTreeMap<PathBuf, Node>,
    record: Option<Vec<u8>>,
    pub log: Vec<OpRecord>,
}

pub fn observe(m: &Removal) -> Observed {
    observe_folder(&m.f, &m.folder, &m.git_dir)
}

pub fn observe_folder(f: &Fixture, folder: &Path, git_dir: &Path) -> Observed {
    Observed {
        refs: refs(f.git), index: f.git.index_tree(folder).unwrap(),
        files: f.files.tree().into_iter().filter(|(path, _)| path.starts_with(folder)).collect(),
        record: f.files.read(&git_dir.join("wuji-folder.json")).unwrap(), log: records(f),
    }
}
