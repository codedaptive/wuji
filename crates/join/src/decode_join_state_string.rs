//! decode_join_state_string: reads one JSON string of wuji-join.json with oplog's parse_json_string.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::decode_join_state_literal::decode_join_state_literal;
use oplog::{parse_json_string, JsonError};

/// The string whose opening quote is at byte `at`, and the index after its closing quote.
pub(crate) fn decode_join_state_string(body: &str, at: usize) -> Result<(String, usize), String> {
    parse_json_string(body, decode_join_state_literal(body, at, "\"")?).map_err(|error| match error {
        JsonError::EndOfInput => {
            format!("the state file's text could not be read: it ends inside the string starting at byte {at}")
        }
        JsonError::Invalid(why) => format!("the state file's text could not be read: {why}"),
    })
}
