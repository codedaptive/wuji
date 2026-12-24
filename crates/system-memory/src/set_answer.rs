use crate::{Answer, Memory};
use std::path::Path;

impl Memory {
    pub fn set_answer(&self, program: &Path, answer: Answer) {
        self.lock().answers.insert(program.to_owned(), answer);
    }
}
