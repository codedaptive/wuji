use crate::state::State;
use std::io::{self, ErrorKind};
use std::path::Path;

impl State {
    pub fn refuse_marked(&self, dir: &Path) -> io::Result<()> {
        match self.first_marked(dir) {
            Some(_) => Err(ErrorKind::PermissionDenied.into()),
            None => Ok(()),
        }
    }
}
