use crate::write_replaced::write_replaced;
use std::io;
use std::path::Path;

pub(crate) fn write_whole_executable(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_replaced(path, bytes, |file| crate::set_exec_bits::set_exec_bits(file, 0o755))
}
