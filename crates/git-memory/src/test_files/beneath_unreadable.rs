use super::guards::Guards;
use std::path::Path;

impl Guards<'_> {
    pub(super) fn beneath_unreadable(&self, path: &Path) -> bool {
        path.ancestors().skip(1).any(|a| self.unreadable.contains(a))
    }
}
