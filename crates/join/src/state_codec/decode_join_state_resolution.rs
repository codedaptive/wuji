//! decode_join_state_resolution: reads one entry of the resolutions array of wuji-join.json into a resolution pair.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::state_codec::decode_join_state_string::decode_join_state_string;
use crate::resolution::decode_resolution_value::decode_resolution_value;
use crate::resolution::resolution_pair::ResolutionPair;
use crate::resolution::resolution_value_name::RESOLUTION_VALUE;

/// One string `<key> <before> <after>`, split at its first space and read as the value pair `resolution <key>`.
pub(crate) fn decode_join_state_resolution(body: &str, at: usize) -> Result<(ResolutionPair, usize), String> {
    let (text, next) = decode_join_state_string(body, at)?;
    let (key, value) = text.split_once(' ').unwrap_or((&text, ""));
    let name = format!("{RESOLUTION_VALUE}{key}");
    let pair = decode_resolution_value(&name, value).unwrap_or_else(|| Err(format!("{name}: not a resolution")));
    pair.map(|pair| (pair, next)).map_err(|why| format!("at byte {at}: {why}"))
}
