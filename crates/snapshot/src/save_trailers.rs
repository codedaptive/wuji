use wuji_types::{wuji_trailer_pairs, ChangeId, SnapshotTarget, WujiTrailers};

pub(crate) fn save_trailers(change_id: Option<&ChangeId>, target: &SnapshotTarget) -> Vec<(String, String)> {
    match target {
        SnapshotTarget::Request { zone, request, .. } => wuji_trailer_pairs(&WujiTrailers {
            change_id: change_id.cloned(),
            request: Some(request.clone()),
            zone: Some(zone.clone()),
        }),
        SnapshotTarget::Checkout { .. } => vec![],
    }
}
