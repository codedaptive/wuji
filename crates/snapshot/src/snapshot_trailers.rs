use wuji_types::{wuji_trailer_pairs, SnapshotTarget, WujiTrailers};

pub(crate) fn snapshot_trailers(target: &SnapshotTarget) -> Vec<(String, String)> {
    match target {
        SnapshotTarget::Request { zone, request, .. } => wuji_trailer_pairs(&WujiTrailers {
            change_id: None,
            request: Some(request.clone()),
            zone: Some(zone.clone()),
        }),
        SnapshotTarget::Checkout { .. } => vec![],
    }
}
