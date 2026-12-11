use crate::squash::WUJI_SQUASH_REQUEST_KEY;
use gitio::Oid;
use oplog::{squash_of_pair, wuji_trailer_pairs, ChangeId, WujiTrailers};

pub(crate) fn squash_trailer_pairs(
    change_id: &ChangeId,
    zone: &str,
    source: &Oid,
    request: Option<&str>,
) -> Vec<(String, String)> {
    let trailers = WujiTrailers { change_id: Some(change_id.clone()), request: None, zone: Some(zone.to_string()) };
    let mut pairs = wuji_trailer_pairs(&trailers);
    pairs.push(squash_of_pair(&source.to_string()));
    pairs.extend(request.map(|request| (WUJI_SQUASH_REQUEST_KEY.to_string(), request.to_string())));
    pairs
}
