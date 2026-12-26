use wuji_types::{ContentOn, FolderError, Kept, RefMove};

use super::kept_on::KEPT_ON;

pub(crate) fn recorded_kept(
    op_id: &str,
    moves: &[RefMove],
    values: &[(String, String)],
) -> Result<Option<Kept>, FolderError> {
    let Some(created) = moves.iter().find(|movement| movement.old.is_none()) else {
        return Ok(None);
    };
    let on = match values.iter().find(|(key, _)| key == KEPT_ON).map(|(_, value)| value.as_str()) {
        Some("zone") | None => ContentOn::Zone,
        Some("origin") => ContentOn::Origin,
        Some("parent") => ContentOn::Parent,
        Some(value) => {
            return Err(FolderError::Oplog(wuji_types::OplogError::Malformed {
                line: None,
                reason: format!("op {op_id} recorded kept.on {value:?}, which is none of zone, origin or parent"),
            }))
        }
    };
    Ok(Some(Kept { ref_name: created.refname.clone(), on }))
}
