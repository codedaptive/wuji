use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formatter {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub timeout: Duration,
}
