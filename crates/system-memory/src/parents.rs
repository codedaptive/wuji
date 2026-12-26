use crate::state::State;
use std::io;
use std::path::Path;

impl State {
    pub fn parents(&mut self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            self.refuse_marked(parent)?;
            self.directories(parent)?;
        }
        Ok(())
    }
}
