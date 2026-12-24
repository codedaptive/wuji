use crate::{executable::EXECUTABLE, write_replaced::write_replaced, Memory, Method};
use std::io;
use std::path::Path;

pub(crate) fn write_whole_executable(memory: &Memory, path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_replaced(memory, Method::WriteWholeExecutable, path, bytes, EXECUTABLE)
}
