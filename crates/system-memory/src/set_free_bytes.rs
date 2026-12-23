use crate::Memory;

impl Memory {
    pub fn set_free_bytes(&self, volume: u64, bytes: u64) {
        self.lock().free.insert(volume, bytes);
    }
}
