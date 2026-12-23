use crate::canonical::canonical;
use crate::measure_nodes::measure_nodes;
use crate::{copy_build_dir::copy_build_dir, move_tree::move_tree, Memory, Method, Node};
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;
use wuji_types::{BuildDirClone, EntryFacts, FsEntryKind, TreeSize};

impl FileSystem for Memory {
    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        let mut state = self.lock();
        state.check(Method::Read)?;
        if state.vanish_before_read(path) {
            let resolved = state.resolve(path, false)?;
            state.tree.remove(&resolved);
        }
        match state.tree.get(&state.resolve(path, true)?) {
            Some(Node::File(data, _)) => Ok(Some(data.clone())),
            Some(_) => Err(ErrorKind::IsADirectory.into()),
            None => Ok(None),
        }
    }

    fn write_whole(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut state = self.lock();
        state.check(Method::WriteWhole)?;
        let path = state.resolve(path, false)?;
        state.parents(&path)?;
        let mtime = match state.tree.get(&path) {
            Some(Node::Folder(_)) => return Err(ErrorKind::IsADirectory.into()),
            Some(Node::File(_, secs)) => *secs,
            _ => 0,
        };
        state.tree.insert(path, Node::File(bytes.to_vec(), mtime));
        Ok(())
    }

    fn append_line(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut state = self.lock();
        state.check(Method::AppendLine)?;
        let path = state.resolve(path, true)?;
        state.parents(&path)?;
        let Node::File(data, _) = state.tree.entry(path).or_insert_with(|| Node::File(Vec::new(), 0)) else {
            return Err(ErrorKind::IsADirectory.into());
        };
        if !data.is_empty() && !data.ends_with(b"\n") {
            data.push(b'\n');
        }
        data.extend_from_slice(bytes);
        data.push(b'\n');
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> io::Result<bool> {
        let mut state = self.lock();
        state.check(Method::RemoveFile)?;
        let resolved = state.resolve(path, false)?;
        if matches!(state.tree.get(&resolved), Some(Node::Folder(_))) {
            return Err(ErrorKind::IsADirectory.into());
        }
        let vanished = state.vanish.remove(path);
        Ok(state.tree.remove(&resolved).is_some() && !vanished)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut state = self.lock();
        state.check(Method::Rename)?;
        move_tree(&mut state, from, to)
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        let mut state = self.lock();
        state.check(Method::CreateDirAll)?;
        let path = state.resolve(path, true)?;
        state.directories(&path)
    }

    fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>> {
        let mut state = self.lock();
        state.check(Method::List)?;
        let dir = state.resolve(dir, true)?;
        match state.tree.get(&dir) {
            None => Ok(None),
            Some(Node::Folder(_)) => Ok(Some(state.tree.keys()
                .filter(|path| path.parent() == Some(&dir))
                .filter_map(|path| path.file_name().map(OsString::from)).collect())),
            Some(_) => Err(ErrorKind::NotADirectory.into()),
        }
    }

    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>> {
        let mut state = self.lock();
        state.check(Method::Entry)?;
        let (kind, size, target) = match state.tree.get(&state.resolve(path, false)?) {
            None => return Ok(None),
            Some(Node::File(data, _)) => (FsEntryKind::File, data.len(), None),
            Some(Node::Folder(_)) => (FsEntryKind::Folder, 0, None),
            Some(Node::Link(dest, _)) => (FsEntryKind::Link, dest.as_os_str().len(), Some(dest.clone())),
        };
        let len = u64::try_from(size).map_err(io::Error::other)?;
        Ok(Some(EntryFacts { kind, len, target }))
    }

    fn remove_tree(&self, path: &Path) -> io::Result<bool> {
        let mut state = self.lock();
        state.check(Method::RemoveTree)?;
        let path = state.resolve(path, false)?;
        let before = state.tree.len();
        state.tree.retain(|key, _| !key.starts_with(&path));
        Ok(before != state.tree.len())
    }

    fn clone_tree(&self, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
        let mut state = self.lock();
        if let Err(error) = state.check(Method::CloneTree) {
            return BuildDirClone::Refused { dir: dir.into(), why: error.to_string() };
        }
        copy_build_dir(&mut state, parent, folder, dir)
    }

    fn measure_tree(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
        let mut state = self.lock();
        state.check(Method::MeasureTree)?;
        measure_nodes(&mut state, path, skip)
    }

    fn free_bytes(&self, path: &Path) -> io::Result<u64> {
        let mut state = self.lock();
        state.check(Method::FreeBytes)?;
        if path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(ErrorKind::InvalidInput.into());
        }
        Ok(state.free.get(&state.volume(path)?).copied().unwrap_or(u64::MAX))
    }

    fn volume_of(&self, path: &Path) -> io::Result<u64> {
        let mut state = self.lock();
        state.check(Method::VolumeOf)?;
        state.volume(path)
    }

    fn realpath_forgiving(&self, path: &Path) -> PathBuf {
        let state = self.lock();
        wuji_types::realpath_forgiving(path, |p| canonical(&state, p))
    }
}
