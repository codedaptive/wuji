use wuji_types::{LockError, LockName, LockRecord, OplogError, ValuedRecord};

#[derive(Default)]
pub(crate) struct LogState {
    pub records: Vec<ValuedRecord>,
    pub locks: Vec<(LockName, LockRecord)>,
    pub release_fault: Option<LockError>,
    pub failures: Vec<(String, OplogError)>,
    pub seconds: u64,
    pub counter: u128,
}
