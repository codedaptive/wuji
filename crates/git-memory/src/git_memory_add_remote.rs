use crate::GitMemory;

impl GitMemory {
    pub fn add_remote(&self, name: &str, remote: &GitMemory) {
        self.lock().remotes.insert(name.to_owned(), remote.clone());
    }
}
