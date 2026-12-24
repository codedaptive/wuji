use crate::{JoinCall, JoinMemoryAnswer};

#[derive(Default)]
pub(crate) struct JoinState {
    pub calls: Vec<JoinCall>,
    pub answers: Vec<JoinMemoryAnswer>,
}
