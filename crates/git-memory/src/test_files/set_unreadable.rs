use super::TestFiles;
use std::path::Path;

impl TestFiles {
    pub(crate) fn set_unreadable(&self, path: &Path) {
        let mut g = self.lock();
        let resolved = g.resolve(path, true)
            .unwrap_or_else(|error| panic!("set_unreadable {}: {error}", path.display()));
        if !g.dirs.contains(&resolved) {
            return;
        }
        g.unreadable.insert(resolved);
    }
}
