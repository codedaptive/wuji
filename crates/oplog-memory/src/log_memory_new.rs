use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use crate::log_state::LogState;
use std::sync::Mutex;

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn new(git: &'a G) -> Self {
        Self {
            git,
            state: Mutex::new(LogState {
                seconds: 1_767_225_600, host: "memory".into(), ..Default::default()
            }),
        }
    }
}
