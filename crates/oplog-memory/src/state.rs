use std::collections::BTreeMap;
use std::io;
use std::time::Duration;
use wuji_types::{LockError, OplogError, PidState};

pub(crate) struct State {
    pub log: Option<Vec<u8>>,
    pub locks: BTreeMap<String, String>,
    pub pids: BTreeMap<u32, PidState>,
    pub pid: u32,
    pub host: Result<String, String>,
    pub unix_nanos: u128,
    pub monotonic: Duration,
    pub counter: u128,
    pub entropy: Option<io::Result<Vec<u8>>>,
    pub faults: Faults,
}

#[derive(Default)]
pub(crate) struct Faults {
    pub log_read: Option<OplogError>,
    pub read_back: Option<OplogError>,
    pub append: Option<OplogError>,
    pub publish: Option<LockError>,
    pub lock_read: Option<LockError>,
    pub remove: Option<LockError>,
    pub list: Option<LockError>,
    pub host_name: Option<LockError>,
    pub fill: Option<io::Error>,
}
