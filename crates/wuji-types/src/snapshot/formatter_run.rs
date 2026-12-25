use crate::FormatterResult;
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatterRun {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub paths: Vec<PathBuf>,
    pub result: FormatterResult,
}
