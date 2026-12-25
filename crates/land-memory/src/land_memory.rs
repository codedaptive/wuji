use crate::land_state::LandState;
use std::sync::Mutex;

#[derive(Default)]
pub struct LandMemory {
    pub(crate) state: Mutex<LandState>,
}
