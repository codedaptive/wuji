use crate::Memory;

impl Memory {
    pub fn set_lock_text(&self, name: &str, text: &str) {
        self.lock().locks.insert(name.into(), text.into());
    }
}
