use super::{
    trailer_value, WujiTrailers, OLD_CHANGE_ID_KEY, OLD_REQUEST_KEY, OLD_ZONE_KEY, WUJI_CHANGE_ID_KEY,
    WUJI_REQUEST_KEY, WUJI_ZONE_KEY,
};
use crate::{ChangeId, ChangeIdError};

pub fn pick_wuji_trailers(pairs: &[(String, String)]) -> Result<WujiTrailers, ChangeIdError> {
    Ok(WujiTrailers {
        change_id: pick_change_id(pairs)?,
        request: trailer_value(pairs, WUJI_REQUEST_KEY, OLD_REQUEST_KEY).map(str::to_string),
        zone: trailer_value(pairs, WUJI_ZONE_KEY, OLD_ZONE_KEY).map(str::to_string),
    })
}

fn pick_change_id(pairs: &[(String, String)]) -> Result<Option<ChangeId>, ChangeIdError> {
    let read_key = if pairs.iter().any(|(key, _)| key.eq_ignore_ascii_case(WUJI_CHANGE_ID_KEY)) {
        WUJI_CHANGE_ID_KEY
    } else {
        OLD_CHANGE_ID_KEY
    };
    let mut change_id = None;
    for (_, value) in pairs.iter().filter(|(key, _)| key.eq_ignore_ascii_case(read_key)) {
        change_id = Some(ChangeId::parse(value)?);
    }
    Ok(change_id)
}
