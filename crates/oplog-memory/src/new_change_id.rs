use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{ChangeId, ChangeIdError};

pub(crate) fn new_change_id<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>,
) -> Result<ChangeId, ChangeIdError> {
    let mut state = log.lock();
    if let Some(error) = state.change_id_fault.take() {
        return Err(error);
    }
    state.counter += 1;
    Ok(ChangeId::from_bytes(state.counter.to_be_bytes()))
}
