use crate::System;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::time::Duration;
use wuji_types::{ChildEnd, ChildExit};

impl wuji_api::Runner for System {
    fn start_detached(&self, program: &Path, argv: &[OsString], folder: &Path) -> io::Result<()> {
        crate::run::start_detached(program, argv, folder)
    }

    fn run_attached(
        &self, program: &Path, argv: &[OsString], folder: &Path, input: Option<&[u8]>,
    ) -> io::Result<ChildEnd> {
        crate::run::run_attached(program, argv, folder, input)
    }

    fn run(
        &self, program: &Path, argv: &[OsString], folder: &Path, limit: Duration,
    ) -> io::Result<ChildExit> {
        crate::run::run_child(program, argv, folder, limit)
    }
}
