use crate::{Answer, Memory, Method, UnboundedCall};
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::Path;
use wuji_types::ChildEnd;

pub(crate) fn run_attached(
    memory: &Memory, program: &Path, argv: &[OsString], folder: &Path, input: Option<&[u8]>,
) -> io::Result<ChildEnd> {
    let mut state = memory.lock();
    state.unbounded_calls.push(UnboundedCall::Attached {
        program: program.to_owned(), argv: argv.to_vec(), folder: folder.to_owned(),
        input: input.map(<[u8]>::to_vec),
    });
    state.check(Method::RunAttached)?;
    match state.answers.get(program).ok_or(ErrorKind::NotFound)? {
        Answer::Exited { code, .. } => Ok(code.map_or(ChildEnd::NoCode, ChildEnd::Code)),
        Answer::Signal(signal) => Ok(ChildEnd::Signal(*signal)),
        Answer::TimedOut { .. } => Err(ErrorKind::TimedOut.into()),
    }
}
