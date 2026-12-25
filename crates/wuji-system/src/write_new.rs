use crate::{open_new::open_new, set_exec_bits::set_exec_bits};
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn write_new(path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> {
    let mut file = open_new(path, mode)?;
    file.write_all(bytes)?;
    if let Some(mode) = mode {
        set_exec_bits(&file, mode)?;
    }
    Ok(())
}
