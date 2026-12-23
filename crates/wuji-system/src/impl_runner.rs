use crate::System;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::time::Duration;
use wuji_types::ChildExit;

impl wuji_api::Runner for System {
    fn run(
        &self, program: &Path, argv: &[OsString], folder: &Path, limit: Duration,
    ) -> io::Result<ChildExit> {
        crate::run::run_child(program, argv, folder, limit)
    }
}
