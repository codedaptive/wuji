use crate::state_codec::decode_join_state_string::decode_join_state_string;
use wuji_types::Oid;

pub(crate) fn decode_join_state_id(body: &str, at: usize) -> Result<(Oid, usize), String> {
    let (hex, next) = decode_join_state_string(body, at)?;
    let oid = Oid::parse(&hex).map_err(|error| format!("at byte {at}: {error}"))?;
    Ok((oid, next))
}
