//! decode_join_state_optional_id: reads one object id or null of wuji-join.json.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::decode_join_state_id::decode_join_state_id;
use crate::decode_join_state_literal::decode_join_state_literal;
use gitio::Oid;

pub(crate) fn decode_join_state_optional_id(body: &str, at: usize) -> Result<(Option<Oid>, usize), String> {
    match decode_join_state_literal(body, at, "null") {
        Ok(next) => Ok((None, next)),
        Err(_) => decode_join_state_id(body, at).map(|(oid, next)| (Some(oid), next)),
    }
}
