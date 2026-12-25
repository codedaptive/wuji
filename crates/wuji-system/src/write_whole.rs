use crate::write_replaced::write_replaced;
use std::io;
use std::path::Path;

pub(crate) fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_replaced(path, bytes, |_| Ok(()))
}
