use crate::{write_replaced::write_replaced, Memory, Method};
use std::io;
use std::path::Path;

pub(crate) fn write_whole(memory: &Memory, path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_replaced(memory, Method::WriteWhole, path, bytes, 0)
}
