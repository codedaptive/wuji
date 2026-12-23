use super::TestFiles;
use std::path::Path;

impl TestFiles {
    pub(crate) fn set_mtime(&self, path: &Path, secs: u64) {
        let mut g = self.lock();
        let Ok(resolved) = g.resolve(path, true) else { return };
        if !g.files.contains_key(&resolved) {
            return;
        }
        *g.clock = (*g.clock).max(secs);
        g.stamps.insert(resolved, secs);
    }
}
