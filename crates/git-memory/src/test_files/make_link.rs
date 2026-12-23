use super::TestFiles;
use std::path::Path;

impl TestFiles {
    pub(crate) fn make_link(&self, target: &Path, link: &Path) {
        self.lock().links.insert(link.to_owned(), target.to_owned());
    }
}
