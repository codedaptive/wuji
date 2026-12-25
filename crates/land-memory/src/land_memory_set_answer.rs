use crate::{LandMemory, LandMemoryAnswer};

impl LandMemory {
    pub fn set_answer(&self, answer: LandMemoryAnswer) {
        self.lock().answers.push(answer);
    }
}
