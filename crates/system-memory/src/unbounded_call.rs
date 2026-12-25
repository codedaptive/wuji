use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnboundedCall {
    Detached { program: PathBuf, argv: Vec<OsString>, folder: PathBuf },
    Attached { program: PathBuf, argv: Vec<OsString>, folder: PathBuf, input: Option<Vec<u8>> },
}
