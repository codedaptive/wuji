use crate::Memory;

impl Memory {
    pub fn log_bytes(&self) -> Option<Vec<u8>> {
        self.lock().log.clone()
    }
}
