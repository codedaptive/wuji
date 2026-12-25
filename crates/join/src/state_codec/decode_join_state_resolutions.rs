//! decode_join_state_resolutions: reads the optional resolutions key of wuji-join.json into a list of resolution pairs.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::state_codec::decode_join_state_array::decode_join_state_array;
use crate::state_codec::decode_join_state_key::decode_join_state_key;
use crate::state_codec::decode_join_state_literal::decode_join_state_literal;
use crate::state_codec::decode_join_state_resolution::decode_join_state_resolution;
use crate::resolution::resolution_pair::ResolutionPair;

/// `,"resolutions":[...]` with at least one entry when the key comes next (encode_join_state writes no empty list);
/// else an empty list, `at` unmoved.
pub(crate) fn decode_join_state_resolutions(body: &str, at: usize) -> Result<(Vec<ResolutionPair>, usize), String> {
    let Ok(at) = decode_join_state_key(body, at, "resolutions") else {
        return Ok((Vec::new(), at));
    };
    if decode_join_state_literal(body, at, "[]").is_ok() {
        return Err(format!("expected a resolution in the resolutions array at byte {at}: it is empty"));
    }
    decode_join_state_array(body, at, decode_join_state_resolution)
}
