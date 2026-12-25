use crate::{Memory, Method, UnboundedCall};
use std::ffi::OsString;
use std::io;
use std::path::Path;

pub(crate) fn start_detached(
    memory: &Memory, program: &Path, argv: &[OsString], folder: &Path,
) -> io::Result<()> {
    let mut state = memory.lock();
    state.unbounded_calls.push(UnboundedCall::Detached {
        program: program.to_owned(), argv: argv.to_vec(), folder: folder.to_owned(),
    });
    state.check(Method::StartDetached)
}
