use crate::{FoldersMemory, FoldersMemoryAnswer};

impl FoldersMemory {
    pub fn set_answer(&self, answer: FoldersMemoryAnswer) {
        self.lock().answers.push(answer);
    }
}
