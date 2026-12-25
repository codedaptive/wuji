use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::time::Duration;
use wuji_types::{ChildEnd, ChildExit};

pub trait Runner {
    fn run(
        &self, program: &Path, argv: &[OsString], folder: &Path, limit: Duration,
    ) -> io::Result<ChildExit>;
    fn start_detached(&self, program: &Path, argv: &[OsString], folder: &Path) -> io::Result<()>;
    fn run_attached(
        &self, program: &Path, argv: &[OsString], folder: &Path, input: Option<&[u8]>,
    ) -> io::Result<ChildEnd>;
}
