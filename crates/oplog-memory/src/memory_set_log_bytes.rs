use crate::Memory;

impl Memory {
    pub fn set_log_bytes(&self, bytes: &[u8]) {
        self.lock().log = Some(bytes.to_vec());
    }
}
