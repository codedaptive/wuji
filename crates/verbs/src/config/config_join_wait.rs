use std::time::Duration;

use wuji_types::JOIN_WAIT_DEFAULT;

use super::Config;

impl Config {
    pub fn join_wait(&self) -> Duration {
        self.join_wait_seconds.map(Duration::from_secs).unwrap_or(JOIN_WAIT_DEFAULT)
    }
}
