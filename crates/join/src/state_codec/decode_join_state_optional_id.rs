use crate::state_codec::decode_join_state_id::decode_join_state_id;
use crate::state_codec::decode_join_state_literal::decode_join_state_literal;
use wuji_types::Oid;

pub(crate) fn decode_join_state_optional_id(body: &str, at: usize) -> Result<(Option<Oid>, usize), String> {
    match decode_join_state_literal(body, at, "null") {
        Ok(next) => Ok((None, next)),
        Err(_) => decode_join_state_id(body, at).map(|(oid, next)| (Some(oid), next)),
    }
}
