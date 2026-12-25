use crate::Memory;
use crate::Method;
use std::io;

impl Memory {
    pub fn fail_once(&self, method: Method, error: io::Error) {
        self.lock().failures.insert(method, (0, error));
    }
}
