use std::ffi::OsString;
use std::path::PathBuf;

/// The caller's test command: Wuji picks no tests, it runs this one in each probe's folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestCommand {
    /// The program to run.
    pub program: PathBuf,
    /// Its arguments, passed as given.
    pub args: Vec<OsString>,
}
