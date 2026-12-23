use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::time::Duration;
use wuji_types::ChildExit;

pub trait Runner {
    fn run(
        &self, program: &Path, argv: &[OsString], folder: &Path, limit: Duration,
    ) -> io::Result<ChildExit>;
}
