use wuji_types::{wuji_trailer_pairs, WujiTrailers};

use wuji_types::SnapshotTarget;

pub(crate) fn snapshot_trailers(target: &SnapshotTarget) -> Vec<(String, String)> {
    wuji_trailer_pairs(&WujiTrailers {
        change_id: None,
        request: Some(target.request.clone()),
        zone: Some(target.zone.clone()),
    })
}
