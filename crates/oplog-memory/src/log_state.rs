use std::{collections::BTreeMap, path::PathBuf};
use wuji_types::{
    ChangeIdError, LockError, LockName, LockRecord, MarkedRecord, OplogError, PidState,
};

#[derive(Default)]
pub(crate) struct LogState {
    pub records: Vec<MarkedRecord>,
    pub locks: Vec<(LockName, LockRecord)>,
    pub release_faults: Vec<(LockName, LockError)>,
    pub failures: Vec<(String, OplogError)>,
    pub seconds: u64,
    pub counter: u128,
    pub host: String,
    pub change_id_fault: Option<ChangeIdError>,
    pub old_folder: Option<PathBuf>,
    pub pids: BTreeMap<u32, PidState>,
}
