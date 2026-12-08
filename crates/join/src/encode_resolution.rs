//! encode_resolution: the text of one remembered-resolutions store entry. encode_resolution_tests covers it;
//! decode_resolution_tests covers the round trip through decode_resolution.

use gitio::Oid;

/// The resolved blob's full hex followed by one newline.
pub(crate) fn encode_resolution(blob: &Oid) -> String {
    format!("{}\n", blob.as_str())
}
