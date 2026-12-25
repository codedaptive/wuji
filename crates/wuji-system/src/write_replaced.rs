use crate::create_beside::create_beside;
use crate::open_new::open_new;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn write_replaced(
    path: &Path, bytes: &[u8], finish: impl FnOnce(&File) -> io::Result<()>,
) -> io::Result<()> {
    let (temp, mut file) = create_beside(path, |temp| open_new(temp, None))?;
    let written = file.write_all(bytes).and_then(|()| finish(&file));
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
