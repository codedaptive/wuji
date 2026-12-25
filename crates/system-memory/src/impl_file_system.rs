use crate::Memory;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;
use wuji_types::{BuildDirClone, EntryFacts, TreeSize};

impl FileSystem for Memory {
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        crate::read::read(self, path)
    }

    fn write_whole(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::write_whole::write_whole(self, path, bytes)
    }

    fn append_line(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::append_line::append_line(self, path, bytes)
    }

    fn remove_file(&self, path: &Path) -> io::Result<bool> {
        crate::remove_file::remove_file(self, path)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        crate::rename::rename(self, from, to)
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        crate::create_dir_all::create_dir_all(self, path)
    }

    fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>> {
        crate::list::list(self, dir)
    }

    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>> {
        crate::entry::entry(self, path)
    }

    fn remove_tree(&self, path: &Path) -> io::Result<bool> {
        crate::remove_tree::remove_tree(self, path)
    }

    fn clone_tree(&self, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
        crate::clone_tree::clone_tree(self, parent, folder, dir)
    }

    fn measure_tree(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
        crate::measure_tree::measure_tree(self, path, skip)
    }

    fn free_bytes(&self, path: &Path) -> io::Result<u64> {
        crate::free_bytes::free_bytes(self, path)
    }

    fn volume_of(&self, path: &Path) -> io::Result<u64> {
        crate::volume_of::volume_of(self, path)
    }

    fn realpath_forgiving(&self, path: &Path) -> PathBuf {
        crate::realpath_forgiving::realpath_forgiving(self, path)
    }

    fn write_whole_executable(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::write_whole_executable::write_whole_executable(self, path, bytes)
    }

    fn write_link(&self, path: &Path, target: &[u8]) -> io::Result<()> {
        crate::write_link::write_link(self, path, target)
    }

    fn runnable(&self, path: &Path) -> bool {
        crate::runnable::runnable(self, path)
    }

    fn write_new(&self, path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> {
        crate::write_new::write_new(self, path, bytes, mode)
    }

    fn write_whole_synced(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::write_whole_synced::write_whole_synced(self, path, bytes)
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        crate::create_dir::create_dir(self, path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        crate::remove_dir::remove_dir(self, path)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        crate::canonicalize::canonicalize(self, path)
    }
}
