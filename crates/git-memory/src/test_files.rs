use crate::GitMemory;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use wuji_api::FileSystem;
use wuji_types::{BuildDirClone, EntryFacts, FsEntryKind, TreeSize};

#[derive(Default)]
pub(crate) struct TestFiles {
    files: Mutex<BTreeMap<PathBuf, Vec<u8>>>,
    dirs: Mutex<BTreeSet<PathBuf>>,
}

impl TestFiles {
    pub(crate) fn repo() -> (GitMemory, Arc<Self>) {
        let files = Arc::new(Self::default());
        let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
        (GitMemory::new(top).with_files(files.clone()), files)
    }
}

impl FileSystem for TestFiles {
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        Ok(self.files.lock().unwrap().get(path).cloned())
    }

    fn write_whole(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.files.lock().unwrap().insert(path.to_owned(), bytes.to_vec());
        Ok(())
    }

    fn append_line(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut files = self.files.lock().unwrap();
        let file = files.entry(path.to_owned()).or_default();
        file.extend_from_slice(bytes);
        file.push(b'\n');
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> io::Result<bool> {
        Ok(self.files.lock().unwrap().remove(path).is_some())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut files = self.files.lock().unwrap();
        let bytes = files.remove(from).ok_or(io::ErrorKind::NotFound)?;
        files.insert(to.to_owned(), bytes);
        Ok(())
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        self.dirs.lock().unwrap().extend(path.ancestors().map(Path::to_owned));
        Ok(())
    }

    fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>> {
        let files = self.files.lock().unwrap();
        let dirs = self.dirs.lock().unwrap();
        let names: BTreeSet<_> = files.keys().chain(dirs.iter())
            .filter_map(|path| path.strip_prefix(dir).ok()?.iter().next())
            .map(OsString::from).collect();
        if names.is_empty() && !dirs.contains(dir) {
            return Ok(None);
        }
        Ok(Some(names.into_iter().collect()))
    }

    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>> {
        if let Some(bytes) = self.files.lock().unwrap().get(path) {
            return Ok(Some(EntryFacts {
                kind: FsEntryKind::File, len: bytes.len().try_into().unwrap(), target: None,
            }));
        }
        Ok(self.list(path)?.map(|_| EntryFacts { kind: FsEntryKind::Folder, len: 0, target: None }))
    }

    fn remove_tree(&self, path: &Path) -> io::Result<bool> {
        let mut files = self.files.lock().unwrap();
        let mut dirs = self.dirs.lock().unwrap();
        let before = files.len() + dirs.len();
        files.retain(|key, _| !key.starts_with(path));
        dirs.retain(|key| !key.starts_with(path));
        Ok(before != files.len() + dirs.len())
    }

    fn clone_tree(&self, _: &Path, _: &Path, dir: &str) -> BuildDirClone {
        BuildDirClone::Absent { dir: dir.into() }
    }

    fn measure_tree(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
        let bytes = self.files.lock().unwrap().iter()
            .filter(|(key, _)| key.starts_with(path) && !skip.iter().any(|dir| key.starts_with(path.join(dir))))
            .map(|(_, data)| u64::try_from(data.len()).unwrap()).sum();
        Ok(TreeSize { bytes, newest: None })
    }

    fn free_bytes(&self, _: &Path) -> io::Result<u64> {
        Ok(0)
    }

    fn volume_of(&self, _: &Path) -> io::Result<u64> {
        Ok(0)
    }
}
