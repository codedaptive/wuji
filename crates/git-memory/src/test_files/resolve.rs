use super::guards::Guards;
use std::io;
use std::path::{Path, PathBuf};

impl Guards<'_> {
    pub(super) fn resolve(&self, path: &Path, follow_last: bool) -> io::Result<PathBuf> {
        let mut result = path.to_owned();
        'resolve: for _ in 0..=40 {
            if self.beneath_unreadable(&result) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            for prefix in result.ancestors().skip(usize::from(!follow_last)) {
                if let Some(target) = self.links.get(prefix) {
                    let mut dest = prefix.parent().unwrap_or(Path::new("")).join(target);
                    dest.extend(result.iter().skip(prefix.iter().count()));
                    result = dest;
                    continue 'resolve;
                }
                if prefix != result && self.files.contains_key(prefix) {
                    return Err(io::ErrorKind::NotADirectory.into());
                }
            }
            return Ok(result);
        }
        Err(io::Error::other("too many symbolic links"))
    }
}
