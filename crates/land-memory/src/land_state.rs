use crate::{LandCall, LandMemoryAnswer};

#[derive(Default)]
pub(crate) struct LandState {
    pub calls: Vec<LandCall>,
    pub answers: Vec<LandMemoryAnswer>,
}
