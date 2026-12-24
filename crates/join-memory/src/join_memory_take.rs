use crate::{JoinMemory, JoinMemoryAnswer};
use wuji_api::GitRefs;

impl<G: ?Sized + GitRefs> JoinMemory<'_, G> {
    pub(crate) fn take<T>(
        &self, method: &str, mut pick: impl FnMut(JoinMemoryAnswer) -> Result<T, JoinMemoryAnswer>,
    ) -> T {
        let mut state = self.lock();
        let mut rest = std::mem::take(&mut state.answers).into_iter();
        let mut kept = Vec::new();
        let taken = rest.by_ref().find_map(|answer| pick(answer).map_err(|answer| kept.push(answer)).ok());
        kept.extend(rest);
        state.answers = kept;
        drop(state);
        taken.unwrap_or_else(|| panic!("JoinMemory: no answer set for {method}"))
    }
}
