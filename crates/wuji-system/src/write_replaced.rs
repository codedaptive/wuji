use crate::create_beside::create_beside;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn write_replaced(
    path: &Path, bytes: &[u8], finish: impl FnOnce(&File) -> io::Result<()>,
) -> io::Result<()> {
    let (temp, mut file) = create_beside(path, |temp| OpenOptions::new().write(true).create_new(true).open(temp))?;
    let written = file.write_all(bytes).and_then(|()| finish(&file));
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
