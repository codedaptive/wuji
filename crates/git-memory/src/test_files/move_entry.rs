use super::{guards::Guards, has_children::has_children, is_folder::is_folder};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

impl Guards<'_> {
    pub(super) fn move_entry(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let from = self.resolve(from, false)?;
        let folder = is_folder(self, &from);
        if !folder && !self.files.contains_key(&from) && !self.links.contains_key(&from) {
            return Err(ErrorKind::NotFound.into());
        }
        let to = self.resolve(to, false)?;
        if from == to {
            return Ok(());
        }
        check_destination(self, &from, &to, folder)?;
        move_keys(&mut self.files, &from, &to);
        move_keys(&mut self.links, &from, &to);
        move_keys(&mut self.stamps, &from, &to);
        self.marks.remove(&to);
        move_paths(&mut self.marks, &from, &to);
        move_paths(&mut self.unreadable, &from, &to);
        move_paths(&mut self.dirs, &from, &to);
        Ok(())
    }
}

fn check_destination(g: &Guards<'_>, from: &Path, to: &Path, folder: bool) -> io::Result<()> {
    if to.ancestors().skip(1).any(|a| g.unreadable.contains(a)) {
        return Err(ErrorKind::PermissionDenied.into());
    }
    if to.starts_with(from) {
        return Err(ErrorKind::InvalidInput.into());
    }
    if folder && has_children(g, to) {
        return Err(ErrorKind::DirectoryNotEmpty.into());
    }
    if folder && g.unreadable.contains(to) {
        return Err(ErrorKind::PermissionDenied.into());
    }
    if !folder && is_folder(g, to) {
        return Err(ErrorKind::IsADirectory.into());
    }
    if folder && (g.files.contains_key(to) || g.links.contains_key(to)) {
        return Err(ErrorKind::NotADirectory.into());
    }
    if to.parent().is_some_and(|p| !p.as_os_str().is_empty() && !is_folder(g, p)) {
        return Err(ErrorKind::NotFound.into());
    }
    if folder && g.unreadable.contains(from) && from.parent() != to.parent() {
        return Err(ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

fn destination(path: &Path, from: &Path, to: &Path) -> PathBuf {
    let mut dest = to.to_owned();
    dest.extend(path.iter().skip(from.iter().count()));
    dest
}

fn move_keys<T>(map: &mut BTreeMap<PathBuf, T>, from: &Path, to: &Path) {
    map.remove(to);
    let paths: Vec<_> = map.keys().filter(|p| p.starts_with(from)).cloned().collect();
    for path in paths {
        if let Some(value) = map.remove(&path) {
            map.insert(destination(&path, from, to), value);
        }
    }
}

fn move_paths(set: &mut BTreeSet<PathBuf>, from: &Path, to: &Path) {
    let paths: Vec<_> = set.iter().filter(|p| p.starts_with(from)).cloned().collect();
    for path in paths {
        set.remove(&path);
        set.insert(destination(&path, from, to));
    }
}
