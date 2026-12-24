use wuji_types::{ChangeId, Oid, WujiTrailers};

use super::RereviewError;

pub(crate) fn same_change(
    reviewed: &Oid,
    reviewed_trailers: &WujiTrailers,
    new: &Oid,
    new_trailers: &WujiTrailers,
) -> Result<ChangeId, RereviewError> {
    match (&reviewed_trailers.change_id, &new_trailers.change_id) {
        (Some(a), Some(b)) if a == b => Ok(a.clone()),
        (reviewed_id, new_id) => Err(RereviewError::NotSameChange {
            reviewed: reviewed.clone(),
            reviewed_id: reviewed_id.clone(),
            new: new.clone(),
            new_id: new_id.clone(),
        }),
    }
}
