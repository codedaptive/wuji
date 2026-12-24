use super::guards::Guards;
use std::path::Path;

impl Guards<'_> {
    pub(super) fn runnable(&self, path: &Path) -> bool {
        self.resolve(path, true)
            .is_ok_and(|path| self.files.contains_key(&path) && (!cfg!(unix) || self.marks.contains(&path)))
    }
}
