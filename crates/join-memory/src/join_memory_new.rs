use crate::join_state::JoinState;
use crate::JoinMemory;
use std::sync::Mutex;
use wuji_api::GitRefs;

impl<'a, G: ?Sized + GitRefs> JoinMemory<'a, G> {
    pub fn new(git: &'a G) -> Self {
        Self { git, state: Mutex::new(JoinState::default()) }
    }
}
