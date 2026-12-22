use crate::Memory;

impl Memory {
    pub fn set_host_name(&self, host: Result<String, String>) {
        self.lock().host = host;
    }
}
