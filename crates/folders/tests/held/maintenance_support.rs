use crate::support::folder_log;
use crate::support::{run, setup, Fixture};
use folders::{make_request_folder_waiting, FolderError};
use crate::FOLDERS_WAIT;
use gitio::Git;
use oplog::{with_lock, HeldLockError, KillPidProbe, LockName};
#[cfg(unix)]
use oplog::OpRecord;
#[cfg(unix)]
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const ACTOR: &str = "folders-maintenance-integration-caller";
pub const BRANCH: &str = "refs/heads/req/red/one";
pub const SNAP: &str = "refs/wuji/snap/red/one";

pub struct Removal { pub f: Fixture, pub folder: PathBuf, pub git_dir: PathBuf }
impl Removal {
    pub fn new() -> Self {
        let f = Fixture::new();
        run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
        let folder = f.repo.path.join("removable");
        make_request_folder_waiting(&setup(&f.git, &folder), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        let git_dir = f.git.git_dir(&folder).unwrap();
        Self { f, folder, git_dir }
    }
    pub fn snapshot(&self) { run(&self.f.git, &["update-ref", SNAP, self.f.head.as_str()]); }
}
pub fn caller<T>(git: &Git, common: &Path, work: impl FnOnce() -> Result<T, FolderError>) -> Result<T, FolderError> {
    match with_lock(git, common, &LockName::Folders, "maintenance-integration", &KillPidProbe, || {
        oplog::recover(git, common).map_err(FolderError::Oplog)?;
        work()
    }) {
        Ok(value) => Ok(value),
        Err(HeldLockError::Work(error)) => Err(error),
        Err(other) => panic!("unexpected caller-lock failure: {other:?}"),
    }
}

#[cfg(unix)]
pub fn refs(git: &Git) -> BTreeMap<String, String> {
    String::from_utf8(run(git, &["for-each-ref", "--format=%(refname) %(objectname)"])).unwrap().lines()
        .map(|line| { let (name, id) = line.split_once(' ').unwrap(); (name.into(), id.into()) }).collect()
}
#[cfg(unix)]
pub fn records(f: &Fixture) -> Vec<OpRecord> { oplog::read_op_log(&f.common).unwrap().records }
