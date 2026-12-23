use wuji_types::{LockName, LockRecord, OplogError, ValuedRecord};

#[derive(Default)]
pub(crate) struct LogState {
    pub records: Vec<ValuedRecord>,
    pub locks: Vec<(LockName, LockRecord)>,
    pub failures: Vec<(String, OplogError)>,
    pub seconds: u64,
    pub counter: u128,
}
