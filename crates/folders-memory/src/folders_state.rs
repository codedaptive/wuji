use crate::{FoldersCall, FoldersMemoryAnswer};

#[derive(Default)]
pub(crate) struct FoldersState {
    pub calls: Vec<FoldersCall>,
    pub answers: Vec<FoldersMemoryAnswer>,
}
