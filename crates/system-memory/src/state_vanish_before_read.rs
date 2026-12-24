use crate::state::State;
use std::path::Path;

impl State {
    pub fn vanish_before_read(&mut self, path: &Path) -> bool {
        let Some(remaining) = self.vanish_before_read.get_mut(path) else { return false };
        if *remaining > 1 {
            *remaining -= 1;
            return false;
        }
        self.vanish_before_read.remove(path);
        true
    }
}
