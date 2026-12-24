use wuji_types::{LockError, LockName, LockRecord, MarkedRecord, OplogError};

#[derive(Default)]
pub(crate) struct LogState {
    pub records: Vec<MarkedRecord>,
    pub locks: Vec<(LockName, LockRecord)>,
    pub release_fault: Option<LockError>,
    pub failures: Vec<(String, OplogError)>,
    pub seconds: u64,
    pub counter: u128,
    pub host: String,
}
