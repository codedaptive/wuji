use crate::join_state::JoinState;
use std::sync::Mutex;
use wuji_api::GitRefs;

pub struct JoinMemory<'a, G: ?Sized + GitRefs> {
    pub(crate) git: &'a G,
    pub(crate) state: Mutex<JoinState>,
}
