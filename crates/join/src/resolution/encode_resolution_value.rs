//! encode_resolution_value: one ResolutionPair as the name and value of a resolve op's value pair.
//! encode_resolution_value_tests covers it, with and without a before.

use crate::resolution::resolution_pair::ResolutionPair;
use crate::resolution::resolution_value_name::RESOLUTION_VALUE;

/// (`resolution <key>`, `<before> <after>`): each blob as its full hex, `<before>` as `none` when the key had no
/// entry before the join wrote it.
pub(crate) fn encode_resolution_value(pair: &ResolutionPair) -> (String, String) {
    let before = pair.before.as_ref().map_or_else(|| "none".to_string(), ToString::to_string);
    (format!("{RESOLUTION_VALUE}{}", pair.key), format!("{before} {}", pair.after))
}
