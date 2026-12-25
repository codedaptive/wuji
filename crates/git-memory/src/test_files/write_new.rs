use super::guards::Guards;
use std::io;
use std::path::Path;

impl Guards<'_> {
    pub(super) fn write_new(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let path = self.new_path(path)?;
        self.stamp(&path);
        self.files.insert(path, bytes.to_vec());
        Ok(())
    }
}
