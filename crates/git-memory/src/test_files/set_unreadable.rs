use super::TestFiles;
use std::path::Path;

impl TestFiles {
    pub(crate) fn set_unreadable(&self, path: &Path) {
        let mut g = self.lock();
        let Ok(resolved) = g.resolve(path, true) else { return };
        if !g.dirs.contains(&resolved) {
            return;
        }
        g.unreadable.insert(resolved);
    }
}
