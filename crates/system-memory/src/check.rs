use crate::state::State;
use crate::Method;
use std::io;

impl State {
    pub fn check(&mut self, method: Method) -> io::Result<()> {
        match self.failures.get_mut(&method) {
            Some((skip, _)) if *skip > 0 => {
                *skip -= 1;
                Ok(())
            }
            _ => self.failures.remove(&method).map_or(Ok(()), |(_, error)| Err(error)),
        }
    }
}
