use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunCall {
    pub program: PathBuf,
    pub argv: Vec<OsString>,
    pub folder: PathBuf,
    pub limit: Duration,
}
