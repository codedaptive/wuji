use wuji_types::SnapshotTarget;
use wuji_types::{wuji_trailer_pairs, ChangeId, WujiTrailers};

pub(crate) fn save_trailers(change_id: &ChangeId, target: &SnapshotTarget) -> Vec<(String, String)> {
    wuji_trailer_pairs(&WujiTrailers {
        change_id: Some(change_id.clone()),
        request: Some(target.request.clone()),
        zone: Some(target.zone.clone()),
    })
}
