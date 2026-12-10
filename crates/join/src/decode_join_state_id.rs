//! decode_join_state_id: reads one object id string of wuji-join.json into an Oid.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::decode_join_state_string::decode_join_state_string;
use gitio::Oid;

pub(crate) fn decode_join_state_id(body: &str, at: usize) -> Result<(Oid, usize), String> {
    let (hex, next) = decode_join_state_string(body, at)?;
    let oid = Oid::parse(&hex).map_err(|error| format!("at byte {at}: {error}"))?;
    Ok((oid, next))
}
