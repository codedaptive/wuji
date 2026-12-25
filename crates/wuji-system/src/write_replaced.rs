use crate::{create_beside::create_beside, set_exec_bits::set_exec_bits};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn write_replaced(path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> {
    let (temp, mut file) = create_beside(path, |temp| OpenOptions::new().write(true).create_new(true).open(temp))?;
    let written = file
        .write_all(bytes)
        .and_then(|()| mode.map_or(Ok(()), |mode| set_exec_bits(&file, mode)));
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
