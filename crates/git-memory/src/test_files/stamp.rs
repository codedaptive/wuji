use super::guards::Guards;
use std::path::Path;

impl Guards<'_> {
    pub(super) fn stamp(&mut self, path: &Path) {
        *self.clock += 1;
        self.stamps.insert(path.to_owned(), *self.clock);
    }
}
