use super::guards::Guards;
use std::io;
use std::path::Path;

impl Guards<'_> {
    pub(super) fn parents(&mut self, path: &Path) -> io::Result<()> {
        let mut missing = Vec::new();
        for dir in path.ancestors().skip(1) {
            if dir.as_os_str().is_empty() || self.dirs.contains(dir) {
                break;
            }
            if self.files.contains_key(dir) || self.links.contains_key(dir) {
                return Err(io::ErrorKind::NotADirectory.into());
            }
            missing.push(dir.to_owned());
        }
        self.dirs.extend(missing);
        Ok(())
    }
}
