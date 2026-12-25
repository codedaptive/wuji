use super::guards::Guards;
use std::io;
use std::path::Path;

impl Guards<'_> {
    pub(super) fn create_dir(&mut self, path: &Path) -> io::Result<()> {
        let path = self.new_path(path)?;
        self.stamp(&path);
        self.dirs.insert(path);
        Ok(())
    }
}
