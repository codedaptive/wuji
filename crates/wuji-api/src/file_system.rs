use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use wuji_types::{BuildDirClone, EntryFacts, TreeSize};

pub trait FileSystem {
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>>;
    fn write_whole(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn append_line(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn remove_file(&self, path: &Path) -> io::Result<bool>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn create_dir_all(&self, path: &Path) -> io::Result<()>;
    fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>>;
    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>>;
    fn remove_tree(&self, path: &Path) -> io::Result<bool>;
    fn clone_tree(&self, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone;
    fn measure_tree(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize>;
    fn free_bytes(&self, path: &Path) -> io::Result<u64>;
    fn volume_of(&self, path: &Path) -> io::Result<u64>;
    fn realpath_forgiving(&self, path: &Path) -> PathBuf;
    fn write_whole_executable(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn write_link(&self, path: &Path, target: &[u8]) -> io::Result<()>;
    fn runnable(&self, path: &Path) -> bool;
}
