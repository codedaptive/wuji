use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub(crate) fn append_line(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    let mut file = OpenOptions::new().create(true).read(true).append(true).open(path)?;
    let mut line = Vec::with_capacity(bytes.len() + 2);
    if file.metadata()?.len() != 0 {
        file.seek(SeekFrom::End(-1))?;
        let mut tail = [0];
        file.read_exact(&mut tail)?;
        if tail != [b'\n'] {
            line.push(b'\n');
        }
    }
    line.extend_from_slice(bytes);
    line.push(b'\n');
    if file.write(&line)? != line.len() {
        return Err(io::ErrorKind::WriteZero.into());
    }
    file.sync_all()?;
    #[cfg(unix)]
    fs::File::open(if folder.as_os_str().is_empty() { Path::new(".") } else { folder })?.sync_all()?;
    Ok(())
}
