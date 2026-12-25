//! decode_join_state_flag: reads one true or false of wuji-join.json.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::state_codec::decode_join_state_literal::decode_join_state_literal;

pub(crate) fn decode_join_state_flag(body: &str, at: usize) -> Result<(bool, usize), String> {
    let read = |word, value| decode_join_state_literal(body, at, word).map(|next| (value, next));
    read("true", true).or_else(|_| read("false", false)).map_err(|_| format!("expected true or false at byte {at}"))
}
