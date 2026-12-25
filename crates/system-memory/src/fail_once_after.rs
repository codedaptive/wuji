use crate::Memory;
use crate::Method;
use std::io;

impl Memory {
    pub fn fail_once_after(&self, method: Method, skip: usize, error: io::Error) {
        self.lock().failures.insert(method, (skip, error));
    }
}
