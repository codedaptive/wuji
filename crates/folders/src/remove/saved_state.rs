use std::path::PathBuf;

pub(crate) struct SavedState<'a> {
    pub(crate) saved: bool,
    pub(crate) refused: &'a [PathBuf],
    pub(crate) cap: Option<u64>,
}
