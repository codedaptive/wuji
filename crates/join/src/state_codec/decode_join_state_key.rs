//! decode_join_state_key: matches the separator and key before a value of wuji-join.json.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::state_codec::decode_join_state_literal::decode_join_state_literal;

/// The index after `,"<name>":`, the separator and key encode_join_state writes before each value but the first.
pub(crate) fn decode_join_state_key(body: &str, at: usize, name: &str) -> Result<usize, String> {
    decode_join_state_literal(body, at, &format!(",\"{name}\":"))
}
