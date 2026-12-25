use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestCommand {
    pub program: PathBuf,
    pub args: Vec<OsString>,
}
