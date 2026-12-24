use crate::state::State;
use crate::Method;
use std::io;

impl State {
    pub fn check(&mut self, method: Method) -> io::Result<()> {
        match self.failures.remove(&method) {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}
