//! decode_resolution: reads the text of one remembered-resolutions store entry. decode_resolution_tests covers
//! well-formed entries, the round trip through encode_resolution, and each refusal.

use gitio::Oid;

/// The resolved blob's id when `text` is exactly one object id followed by one newline; anything else (no newline,
/// text after it, a second line, text that is not an id, nothing) is None, an entry that reads as unknown.
pub(crate) fn decode_resolution(text: &str) -> Option<Oid> {
    Oid::parse(text.strip_suffix('\n')?).ok()
}
