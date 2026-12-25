use crate::{FoldersMemory, FoldersMemoryAnswer};

impl FoldersMemory {
    pub(crate) fn take<T>(
        &self, method: &str, mut pick: impl FnMut(FoldersMemoryAnswer) -> Result<T, FoldersMemoryAnswer>,
    ) -> T {
        let mut state = self.lock();
        let mut rest = std::mem::take(&mut state.answers).into_iter();
        let mut kept = Vec::new();
        let taken = rest.by_ref().find_map(|answer| pick(answer).map_err(|answer| kept.push(answer)).ok());
        kept.extend(rest);
        state.answers = kept;
        drop(state);
        taken.unwrap_or_else(|| panic!("FoldersMemory: no answer set for {method}"))
    }
}
