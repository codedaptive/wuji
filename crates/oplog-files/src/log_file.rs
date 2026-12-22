use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use wuji_api::OpLogFile;
use wuji_types::OplogError;
use crate::lines_from_end::lines_from_end;

pub struct LogFile(pub(crate) PathBuf);

impl OpLogFile for LogFile {
    fn path(&self) -> &Path {
        &self.0
    }

    fn read(&self) -> Result<Option<Vec<u8>>, OplogError> {
        let Some(mut file) = open_log(self.path())? else { return Ok(None) };
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(|source| io(self.0.clone(), source))?;
        Ok(Some(bytes))
    }

    fn read_back(&self, visit: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), OplogError> {
        let Some(file) = open_log(self.path())? else { return Ok(()) };
        for line in lines_from_end(file, 64 * 1024) {
            if !visit(&line.map_err(|source| io(self.0.clone(), source))?) {
                break;
            }
        }
        Ok(())
    }

    fn append(&self, record: &[u8]) -> Result<(), OplogError> {
        let folder = self.path().parent().unwrap_or(self.path());
        let folder_error = |source| io(folder.to_owned(), source);
        let log_error = |source| io(self.0.clone(), source);
        fs::create_dir_all(folder).map_err(folder_error)?;
        let mut file = OpenOptions::new().read(true).append(true).create(true)
            .open(self.path()).map_err(log_error)?;
        regular(&file).map_err(log_error)?;
        let mut line = Vec::with_capacity(record.len() + 2);
        if matches!(last_byte(&mut file).map_err(log_error)?, Some(b) if b != b'\n') {
            line.push(b'\n');
        }
        line.extend_from_slice(record);
        line.push(b'\n');
        file.write_all(&line).and_then(|()| file.sync_all()).map_err(log_error)?;
        #[cfg(unix)]
        File::open(folder).and_then(|dir| dir.sync_all()).map_err(folder_error)?;
        Ok(())
    }
}

fn open_log(path: &Path) -> Result<Option<File>, OplogError> {
    match File::open(path) {
        Ok(file) => {
            regular(&file).map_err(|source| io(path.to_owned(), source))?;
            Ok(Some(file))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(io(path.to_owned(), source)),
    }
}

fn regular(file: &File) -> io::Result<()> {
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(ErrorKind::InvalidInput, "the op log is not a regular file"));
    }
    Ok(())
}

fn last_byte(file: &mut File) -> std::io::Result<Option<u8>> {
    if file.metadata()?.len() == 0 {
        return Ok(None);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0u8; 1];
    file.read_exact(&mut last)?;
    Ok(Some(last[0]))
}

fn io(path: PathBuf, source: std::io::Error) -> OplogError {
    OplogError::Io { path, source }
}
