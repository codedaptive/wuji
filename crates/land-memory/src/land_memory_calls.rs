use crate::{LandCall, LandMemory};

impl LandMemory {
    pub fn calls(&self) -> Vec<LandCall> {
        self.lock().calls.clone()
    }
}
