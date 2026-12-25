use super::guards::Guards;
use std::io;
use std::path::Path;

impl Guards<'_> {
    pub(super) fn write_whole_synced(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let path = self.write_file(path, bytes)?;
        self.marks.remove(&path);
        Ok(())
    }
}
