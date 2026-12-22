use crate::Memory;
use std::time::Duration;
use wuji_api::Clock;

impl Clock for Memory {
    fn unix_nanos(&self) -> u128 {
        self.lock().unix_nanos
    }

    fn monotonic(&self) -> Duration {
        self.lock().monotonic
    }

    fn sleep(&self, duration: Duration) {
        let mut state = self.lock();
        state.unix_nanos += duration.as_nanos();
        state.monotonic += duration;
    }
}
