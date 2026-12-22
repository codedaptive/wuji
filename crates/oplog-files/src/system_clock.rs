use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use wuji_api::Clock;

pub struct SystemClock(pub(crate) Instant);

impl Clock for SystemClock {
    fn unix_nanos(&self) -> u128 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()
    }

    fn monotonic(&self) -> Duration {
        self.0.elapsed()
    }

    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}
