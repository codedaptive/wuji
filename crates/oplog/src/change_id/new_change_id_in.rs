use wuji_api::OplogStore;
use wuji_types::{ChangeId, ChangeIdError};

pub fn new_change_id_in(store: OplogStore<'_>) -> Result<ChangeId, ChangeIdError> {
    let mut bytes = [0u8; 16];
    store.entropy.fill(&mut bytes).map_err(|source| ChangeIdError::Random { source })?;
    Ok(ChangeId::from_bytes(bytes))
}
