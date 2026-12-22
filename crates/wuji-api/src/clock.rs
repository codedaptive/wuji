use std::time::Duration;

pub trait Clock {
    fn unix_nanos(&self) -> u128;
    fn monotonic(&self) -> Duration;
    fn sleep(&self, duration: Duration);
}
