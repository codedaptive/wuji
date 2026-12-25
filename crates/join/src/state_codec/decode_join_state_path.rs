//! decode_join_state_path: reads one path string of wuji-join.json into a PathBuf.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::state_codec::decode_join_state_string::decode_join_state_string;
use std::path::PathBuf;

pub(crate) fn decode_join_state_path(body: &str, at: usize) -> Result<(PathBuf, usize), String> {
    decode_join_state_string(body, at).map(|(text, next)| (PathBuf::from(text), next))
}
