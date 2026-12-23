use wuji_types::Oid;

/// The resolved blob's id when `text` is exactly one object id followed by one newline; anything else (no newline,
/// text after it, a second line, text that is not an id, nothing) is None, an entry that reads as unknown.
pub(crate) fn decode_resolution(text: &str) -> Option<Oid> {
    Oid::parse(text.strip_suffix('\n')?).ok()
}
