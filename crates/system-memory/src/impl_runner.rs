use crate::{Answer, Memory, Method, RunCall};
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::time::Duration;
use wuji_api::Runner;
use wuji_types::{ChildEnd, ChildExit};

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
            Some(Answer::Exited { code, stderr }) => {
                Ok(ChildExit::Exited { code: *code, stderr: stderr.clone() })
            }
            Some(Answer::TimedOut { stderr }) => {
                Ok(ChildExit::TimedOut { limit, stderr: stderr.clone() })
            }
            Some(Answer::Signal(_)) => Ok(ChildExit::Exited { code: None, stderr: Vec::new() }),
            None => Err(io::ErrorKind::NotFound.into()),
        }
    }

    fn start_detached(&self, program: &Path, argv: &[OsString], folder: &Path) -> io::Result<()> {
        crate::start_detached::start_detached(self, program, argv, folder)
    }

    fn run_attached(
        &self, program: &Path, argv: &[OsString], folder: &Path, input: Option<&[u8]>,
    ) -> io::Result<ChildEnd> {
        crate::run_attached::run_attached(self, program, argv, folder, input)
    }
}
