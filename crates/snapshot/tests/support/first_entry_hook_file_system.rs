use super::FirstEntryHook;
use std::{ffi::OsString, io, path::{Path, PathBuf}};
use wuji_api::FileSystem;
use wuji_types::{BuildDirClone, EntryFacts, TreeSize};

impl FileSystem for FirstEntryHook {
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        self.files.read(path)
    }

    fn write_whole(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.files.write_whole(path, bytes)
    }

    fn write_whole_executable(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.files.write_whole_executable(path, bytes)
    }

    fn write_link(&self, path: &Path, target: &[u8]) -> io::Result<()> {
        self.files.write_link(path, target)
    }

    fn runnable(&self, path: &Path) -> bool {
        self.files.runnable(path)
    }

    fn append_line(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.files.append_line(path, bytes)
    }

    fn remove_file(&self, path: &Path) -> io::Result<bool> {
        self.files.remove_file(path)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.files.rename(from, to)
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        self.files.create_dir_all(path)
    }

    fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>> {
        self.files.list(dir)
    }

    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>> {
        if let Some(action) = self.action.take() {
            action(&*self.files);
        }
        self.files.entry(path)
    }

    fn remove_tree(&self, path: &Path) -> io::Result<bool> {
        self.files.remove_tree(path)
    }

    fn clone_tree(&self, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
        self.files.clone_tree(parent, folder, dir)
    }

    fn measure_tree(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
        self.files.measure_tree(path, skip)
    }

    fn free_bytes(&self, path: &Path) -> io::Result<u64> {
        self.files.free_bytes(path)
    }

    fn volume_of(&self, path: &Path) -> io::Result<u64> {
        self.files.volume_of(path)
    }

    fn realpath_forgiving(&self, path: &Path) -> PathBuf {
        self.files.realpath_forgiving(path)
    }

    fn write_new(&self, path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> {
        self.files.write_new(path, bytes, mode)
    }

    fn write_whole_synced(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.files.write_whole_synced(path, bytes)
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        self.files.create_dir(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        self.files.remove_dir(path)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        self.files.canonicalize(path)
    }
}
