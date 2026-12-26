use super::guards::Guards;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::Path;

impl Guards<'_> {
    pub(super) fn list(&self, dir: &Path) -> io::Result<Option<Vec<OsString>>> {
        let dir = self.resolve(dir, true)?;
        if self.unreadable.contains(&dir) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        if self.files.contains_key(&dir) {
            return Err(ErrorKind::NotADirectory.into());
        }
        let names: BTreeSet<_> = self.files.keys().chain(self.dirs.iter()).chain(self.links.keys())
            .filter_map(|path| path.strip_prefix(&dir).ok()?.iter().next())
            .map(OsString::from).collect();
        if names.is_empty() && !self.dirs.contains(&dir) {
            return Ok(None);
        }
        Ok(Some(names.into_iter().collect()))
    }
}
