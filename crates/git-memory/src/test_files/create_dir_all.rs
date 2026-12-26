use super::guards::Guards;
use std::io::{self, ErrorKind};
use std::path::Path;

impl Guards<'_> {
    pub(super) fn create_dir_all(&mut self, path: &Path) -> io::Result<()> {
        if self.beneath_unreadable(path) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        self.dirs.extend(path.ancestors().map(Path::to_owned));
        Ok(())
    }
}
