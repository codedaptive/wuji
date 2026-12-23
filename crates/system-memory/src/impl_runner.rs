use crate::{Memory, Method, RunCall};
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::time::Duration;
use wuji_api::Runner;
use wuji_types::ChildExit;

impl Runner for Memory {
    fn run(
        &self, program: &Path, argv: &[OsString], folder: &Path, limit: Duration,
    ) -> io::Result<ChildExit> {
        let mut state = self.lock();
        state.calls.push(RunCall {
            program: program.to_owned(),
            argv: argv.to_vec(),
            folder: folder.to_owned(),
            limit,
        });
        state.check(Method::Run)?;
        match state.answers.get(program) {
            Some(ChildExit::Exited { code, stderr }) => {
                Ok(ChildExit::Exited { code: *code, stderr: stderr.clone() })
            }
            Some(ChildExit::TimedOut { limit, stderr }) => {
                Ok(ChildExit::TimedOut { limit: *limit, stderr: stderr.clone() })
            }
            None => Err(io::ErrorKind::NotFound.into()),
        }
    }
}
