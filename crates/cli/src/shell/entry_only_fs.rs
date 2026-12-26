// codechi:test zut

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use wuji_api::FileSystem;
use wuji_types::{BuildDirClone, EntryFacts, FsEntryKind, TreeSize};

pub(crate) struct EntryOnlyFs {
    pub standing: Vec<PathBuf>,
}

#[allow(unused_variables)]
impl FileSystem for EntryOnlyFs {
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> { Ok(None) }
    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>> {
        Ok(self.standing.contains(&path.to_path_buf()).then_some(EntryFacts {
            kind: FsEntryKind::Folder, len: 0, target: None,
        }))
    }
    fn write_whole(&self, path: &Path, bytes: &[u8]) -> io::Result<()> { unimplemented!() }
    fn append_line(&self, path: &Path, bytes: &[u8]) -> io::Result<()> { unimplemented!() }
    fn remove_file(&self, path: &Path) -> io::Result<bool> { unimplemented!() }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> { unimplemented!() }
    fn create_dir_all(&self, path: &Path) -> io::Result<()> { unimplemented!() }
    fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>> { unimplemented!() }
    fn remove_tree(&self, path: &Path) -> io::Result<bool> { unimplemented!() }
    fn clone_tree(&self, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone { unimplemented!() }
    fn measure_tree(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize> { unimplemented!() }
    fn free_bytes(&self, path: &Path) -> io::Result<u64> { unimplemented!() }
    fn volume_of(&self, path: &Path) -> io::Result<u64> { unimplemented!() }
    fn realpath_forgiving(&self, path: &Path) -> PathBuf { unimplemented!() }
    fn write_whole_executable(&self, path: &Path, bytes: &[u8]) -> io::Result<()> { unimplemented!() }
    fn write_link(&self, path: &Path, target: &[u8]) -> io::Result<()> { unimplemented!() }
    fn runnable(&self, path: &Path) -> bool { unimplemented!() }
    fn write_new(&self, path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> { unimplemented!() }
    fn write_whole_synced(&self, path: &Path, bytes: &[u8]) -> io::Result<()> { unimplemented!() }
    fn create_dir(&self, path: &Path) -> io::Result<()> { unimplemented!() }
    fn remove_dir(&self, path: &Path) -> io::Result<()> { unimplemented!() }
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> { unimplemented!() }
}
