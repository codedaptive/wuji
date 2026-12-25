use crate::folders_state::FoldersState;
use std::sync::Mutex;

#[derive(Default)]
pub struct FoldersMemory {
    pub(crate) state: Mutex<FoldersState>,
}
