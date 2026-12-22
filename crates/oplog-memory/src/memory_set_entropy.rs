use crate::Memory;

impl Memory {
    pub fn set_entropy(&self, next: std::io::Result<Vec<u8>>) {
        self.lock().entropy = Some(next);
    }
}
