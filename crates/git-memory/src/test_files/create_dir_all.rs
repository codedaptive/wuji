use super::guards::Guards;
use std::io;
use std::path::Path;

impl Guards<'_> {
    pub(super) fn create_dir_all(&mut self, path: &Path) -> io::Result<()> {
        let path = self.resolve(path, true)?;
        self.dirs.extend(path.ancestors().map(Path::to_owned));
        Ok(())
    }
}
