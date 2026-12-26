use super::{is_folder::is_folder, TestFiles};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;
use wuji_types::{BuildDirClone, EntryFacts, FsEntryKind, TreeSize};

impl FileSystem for TestFiles {
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        let g = self.lock();
        let path = g.resolve(path, true)?;
        match g.files.get(&path) {
            Some(data) => Ok(Some(data.clone())),
            None if is_folder(&g, &path) => Err(ErrorKind::IsADirectory.into()),
            None => Ok(None),
        }
    }

    fn write_new(&self, path: &Path, bytes: &[u8], _mode: Option<u32>) -> io::Result<()> {
        self.lock().write_new(path, bytes)
    }

    fn write_whole(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.write_whole_synced(path, bytes)
    }

    fn write_whole_synced(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.lock().write_whole_synced(path, bytes)
    }

    fn write_whole_executable(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut g = self.lock();
        let path = g.write_file(path, bytes)?;
        g.marks.insert(path);
        Ok(())
    }

    fn write_link(&self, path: &Path, target: &[u8]) -> io::Result<()> {
        let mut g = self.lock();
        g.write_link(path, target)?;
        Ok(())
    }

    fn runnable(&self, path: &Path) -> bool { self.lock().runnable(path) }

    fn append_line(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut g = self.lock();
        let path = g.resolve(path, true)?;
        g.parents(&path)?;
        if is_folder(&g, &path) {
            return Err(ErrorKind::IsADirectory.into());
        }
        let file = g.files.entry(path.clone()).or_default();
        if file.last().is_some_and(|byte| *byte != b'\n') { file.push(b'\n'); }
        file.extend_from_slice(bytes);
        file.push(b'\n');
        g.stamp(&path);
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> io::Result<bool> {
        let mut g = self.lock();
        let path = g.resolve(path, false)?;
        if is_folder(&g, &path) {
            return Err(ErrorKind::IsADirectory.into());
        }
        let link = g.links.remove(&path);
        g.stamps.remove(&path);
        g.marks.remove(&path);
        Ok(g.files.remove(&path).is_some() || link.is_some())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> { self.lock().move_entry(from, to) }
    fn create_dir(&self, path: &Path) -> io::Result<()> { self.lock().create_dir(path) }
    fn remove_dir(&self, path: &Path) -> io::Result<()> { self.lock().remove_dir(path) }
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> { self.lock().canonicalize(path) }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        self.lock().dirs.extend(path.ancestors().map(Path::to_owned));
        Ok(())
    }

    fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>> {
        let g = self.lock();
        let dir = g.resolve(dir, true)?;
        if g.files.contains_key(&dir) {
            return Err(ErrorKind::NotADirectory.into());
        }
        let names: BTreeSet<_> = g.files.keys().chain(g.dirs.iter()).chain(g.links.keys())
            .filter_map(|path| path.strip_prefix(&dir).ok()?.iter().next())
            .map(OsString::from).collect();
        if names.is_empty() && !g.dirs.contains(&dir) {
            return Ok(None);
        }
        Ok(Some(names.into_iter().collect()))
    }

    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>> {
        let g = self.lock();
        let path = g.resolve(path, false)?;
        let (kind, size, target) = if let Some(target) = g.links.get(&path) {
            (FsEntryKind::Link, target.as_os_str().len(), Some(target.clone()))
        } else if let Some(bytes) = g.files.get(&path) {
            (FsEntryKind::File, bytes.len(), None)
        } else if is_folder(&g, &path) {
            (FsEntryKind::Folder, 0, None)
        } else {
            return Ok(None);
        };
        let len = u64::try_from(size).map_err(io::Error::other)?;
        Ok(Some(EntryFacts { kind, len, target }))
    }

    fn remove_tree(&self, path: &Path) -> io::Result<bool> {
        let mut g = self.lock();
        let path = g.resolve(path, false)?;
        if g.unreadable.iter().any(|key| key.starts_with(&path)) { return Err(ErrorKind::PermissionDenied.into()); }
        let before = g.files.len() + g.dirs.len() + g.links.len();
        g.files.retain(|key, _| !key.starts_with(&path));
        g.dirs.retain(|key| !key.starts_with(&path));
        g.links.retain(|key, _| !key.starts_with(&path));
        g.stamps.retain(|key, _| !key.starts_with(&path));
        g.marks.retain(|key| !key.starts_with(&path));
        Ok(before != g.files.len() + g.dirs.len() + g.links.len())
    }

    fn clone_tree(&self, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
        self.lock().copy_tree(parent, folder, dir)
    }

    fn measure_tree(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
        self.lock().tree_size(path, skip)
    }

    fn free_bytes(&self, path: &Path) -> io::Result<u64> {
        if path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(ErrorKind::InvalidInput.into());
        }
        Ok(0)
    }

    fn volume_of(&self, _: &Path) -> io::Result<u64> { Ok(0) }

    fn realpath_forgiving(&self, path: &Path) -> PathBuf {
        let g = self.lock();
        wuji_types::realpath_forgiving(path, |p| g.canonical(p))
    }
}
