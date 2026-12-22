use crate::Memory;
use std::time::Duration;

impl Memory {
    pub fn set_clock_times(&self, unix_nanos: u128, monotonic: Duration) {
        let mut state = self.lock();
        state.unix_nanos = unix_nanos;
        state.monotonic = monotonic;
    }
}
