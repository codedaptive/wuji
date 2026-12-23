use crate::Runner;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub trait RunnerOwner {
    fn runner(&self) -> &dyn Runner;
    fn folder(&self) -> &Path;
    fn exits_with(&self, code: i32, stderr: &str) -> (PathBuf, Vec<OsString>);
    fn runs_past(&self, limit: Duration) -> (PathBuf, Vec<OsString>);
}
