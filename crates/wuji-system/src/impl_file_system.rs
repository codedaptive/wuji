use crate::{build_output, optional::optional, space, System};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use wuji_types::{BuildDirClone, EntryFacts, TreeSize};

impl wuji_api::FileSystem for System {
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        optional(fs::read(path))
    }

    fn write_whole(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::write_whole::write_whole(path, bytes)
    }

    fn write_new(&self, path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> {
        crate::write_new::write_new(path, bytes, mode)
    }

    fn write_whole_synced(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::write_replaced::write_replaced(path, bytes, fs::File::sync_data)
    }

    fn append_line(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::append_line::append_line(path, bytes)
    }

    fn remove_file(&self, path: &Path) -> io::Result<bool> {
        crate::remove_file::remove_file(path)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path)
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        fs::create_dir(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        fs::remove_dir(path)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        fs::canonicalize(path)
    }

    fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>> {
        crate::list::list(dir)
    }

    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>> {
        crate::entry::entry(path)
    }

    fn remove_tree(&self, path: &Path) -> io::Result<bool> {
        crate::remove_tree::remove_tree(path)
    }

    fn clone_tree(&self, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
        build_output::clone_tree(parent, folder, dir)
    }

    fn measure_tree(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
        crate::measure_tree::measure_tree(path, skip)
    }

    fn free_bytes(&self, path: &Path) -> io::Result<u64> {
        space::free_bytes(path)
    }

    fn volume_of(&self, path: &Path) -> io::Result<u64> {
        space::volume_of(path)
    }

    fn realpath_forgiving(&self, path: &Path) -> PathBuf {
        wuji_types::realpath_forgiving(path, |p| fs::canonicalize(p))
    }

    fn write_whole_executable(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::write_whole_executable::write_whole_executable(path, bytes)
    }

    fn write_link(&self, path: &Path, target: &[u8]) -> io::Result<()> {
        crate::write_link::write_link(path, target)
    }

    fn runnable(&self, path: &Path) -> bool {
        crate::runnable::runnable(path)
    }
}
