use crate::state::State;
use std::io::{self, ErrorKind};
use std::path::Path;

impl State {
    pub fn volume(&self, path: &Path) -> io::Result<u64> {
        let path = self.resolve(path, false)?;
        if !self.tree.contains_key(&path) {
            return Err(ErrorKind::NotFound.into());
        }
        Ok(path.ancestors().find_map(|dir| self.volumes.get(dir)).copied().unwrap_or(0))
    }
}
