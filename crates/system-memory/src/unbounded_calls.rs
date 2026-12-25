use crate::{Memory, UnboundedCall};

impl Memory {
    pub fn unbounded_calls(&self) -> Vec<UnboundedCall> {
        self.lock().unbounded_calls.clone()
    }
}
