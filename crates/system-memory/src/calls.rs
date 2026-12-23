use crate::Memory;
use crate::RunCall;

impl Memory {
    pub fn calls(&self) -> Vec<RunCall> {
        self.lock().calls.clone()
    }
}
