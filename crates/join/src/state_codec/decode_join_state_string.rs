use crate::state_codec::decode_join_state_literal::decode_join_state_literal;
use wuji_types::{parse_json_string, JsonError};

pub(crate) fn decode_join_state_string(body: &str, at: usize) -> Result<(String, usize), String> {
    parse_json_string(body, decode_join_state_literal(body, at, "\"")?).map_err(|error| match error {
        JsonError::EndOfInput => {
            format!("the state file's text could not be read: it ends inside the string starting at byte {at}")
        }
        JsonError::Invalid(why) => format!("the state file's text could not be read: {why}"),
    })
}
