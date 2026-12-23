use crate::Memory;
use std::path::Path;
use wuji_types::ChildExit;

impl Memory {
    pub fn set_answer(&self, program: &Path, exit: ChildExit) {
        self.lock().answers.insert(program.to_owned(), exit);
    }
}
