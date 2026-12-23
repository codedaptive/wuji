use crate::{Method, Node, RunCall};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use wuji_types::ChildExit;

#[derive(Default)]
pub(crate) struct State {
    pub tree: BTreeMap<PathBuf, Node>,
    pub volumes: BTreeMap<PathBuf, u64>,
    pub free: BTreeMap<u64, u64>,
    pub answers: BTreeMap<PathBuf, ChildExit>,
    pub calls: Vec<RunCall>,
    pub failures: BTreeMap<Method, io::Error>,
    pub vanish: BTreeSet<PathBuf>,
    pub vanish_before_read: BTreeMap<PathBuf, usize>,
    pub vanish_after_list: BTreeSet<PathBuf>,
}

impl State {
    pub fn vanish_before_read(&mut self, path: &Path) -> bool {
        let Some(remaining) = self.vanish_before_read.get_mut(path) else { return false };
        if *remaining > 1 {
            *remaining -= 1;
            return false;
        }
        self.vanish_before_read.remove(path);
        true
    }

    pub fn check(&mut self, method: Method) -> io::Result<()> {
        match self.failures.remove(&method) {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    pub fn resolve(&self, path: &Path, follow_last: bool) -> io::Result<PathBuf> {
        let mut result = path.to_owned();
        for _ in 0..=40 {
            let mut next = None;
            for prefix in result.ancestors().skip(usize::from(!follow_last)) {
                match self.tree.get(prefix) {
                    Some(Node::Link(target, _)) => {
                        let mut dest = prefix.parent().unwrap_or(Path::new("")).join(target);
                        dest.extend(result.iter().skip(prefix.iter().count()));
                        next = Some(dest);
                        break;
                    }
                    Some(Node::File(_, _)) if prefix != result => return Err(ErrorKind::NotADirectory.into()),
                    _ => {}
                }
            }
            match next {
                Some(path) => result = path,
                None => return Ok(result),
            }
        }
        Err(io::Error::other("too many symbolic links"))
    }

    pub fn directories(&mut self, path: &Path) -> io::Result<()> {
        let mut missing = Vec::new();
        for dir in path.ancestors() {
            match self.tree.get(dir) {
                Some(Node::Folder(_)) => break,
                Some(_) => return Err(ErrorKind::NotADirectory.into()),
                None if !dir.as_os_str().is_empty() => missing.push(dir),
                None => break,
            }
        }
        self.tree.extend(missing.into_iter().map(|dir| (dir.to_owned(), Node::Folder(0))));
        Ok(())
    }

    pub fn parents(&mut self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            self.directories(parent)?;
        }
        Ok(())
    }

    pub fn volume(&self, path: &Path) -> io::Result<u64> {
        let path = self.resolve(path, false)?;
        if !self.tree.contains_key(&path) {
            return Err(ErrorKind::NotFound.into());
        }
        Ok(path.ancestors().find_map(|dir| self.volumes.get(dir)).copied().unwrap_or(0))
    }
}
