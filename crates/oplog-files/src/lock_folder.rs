use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use wuji_api::LockFiles;
use wuji_types::LockError;
use crate::io_error::io_error;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct LockFolder(pub(crate) PathBuf);

impl LockFiles for LockFolder {
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn publish(&self, name: &str, text: &str) -> Result<bool, LockError> {
        fs::create_dir_all(&self.0).map_err(|e| io_error(&self.0, e))?;
        let path = self.path(name);
        let temp = temp_path(&path);
        write_temp(&temp, text.as_bytes()).map_err(|e| io_error(&temp, e))?;
        let linked = fs::hard_link(&temp, &path);
        remove_temp(&temp);
        match linked {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
            Err(e) => Err(io_error(&path, e)),
        }
    }

    fn read(&self, name: &str) -> Result<Option<String>, LockError> {
        let path = self.path(name);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_error(&path, e)),
        }
    }

    fn remove(&self, name: &str) -> Result<bool, LockError> {
        let path = self.path(name);
        match fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(io_error(&path, e)),
        }
    }

    fn list(&self) -> Result<Vec<String>, LockError> {
        let entries = match fs::read_dir(&self.0) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(io_error(&self.0, e)),
        };
        let mut names = Vec::new();
        for entry in entries {
            let file = entry.map_err(|e| io_error(&self.0, e))?.file_name();
            if let Ok(name) = file.into_string() {
                if !name.ends_with(".tmp") {
                    names.push(name);
                }
            }
        }
        names.sort();
        Ok(names)
    }
}

fn temp_path(path: &Path) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let mut name = OsString::from(path.as_os_str());
    name.push(format!(
        ".{}.{}.{}.tmp",
        std::process::id(),
        nanos,
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    PathBuf::from(name)
}

fn write_temp(temp: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(temp)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    if written.is_err() {
        drop(file);
        remove_temp(temp);
    }
    written
}

fn remove_temp(temp: &Path) {
    let _ = std::fs::remove_file(temp);
}
