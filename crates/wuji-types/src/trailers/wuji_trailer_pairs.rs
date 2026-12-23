use super::{WujiTrailers, WUJI_CHANGE_ID_KEY, WUJI_REQUEST_KEY, WUJI_ZONE_KEY};

pub fn wuji_trailer_pairs(trailers: &WujiTrailers) -> Vec<(String, String)> {
    [
        (WUJI_CHANGE_ID_KEY, trailers.change_id.as_ref().map(|id| id.as_str().to_string())),
        (WUJI_REQUEST_KEY, trailers.request.clone()),
        (WUJI_ZONE_KEY, trailers.zone.clone()),
    ]
    .into_iter()
    .filter_map(|(key, value)| value.map(|value| (key.to_string(), value)))
    .collect()
}
