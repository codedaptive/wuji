use crate::GitMemory;

impl GitMemory {
    pub fn unreadable_answer(&self, message: &str) {
        self.lock().unreadable_answer = Some(message.to_owned());
    }
}
