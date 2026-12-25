//! decode_join_state_literal: matches a fixed text at a byte offset of wuji-join.json.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

/// The index after `lit`, which must start at byte `at`.
pub(crate) fn decode_join_state_literal(body: &str, at: usize, lit: &str) -> Result<usize, String> {
    match body.get(at..) {
        Some(rest) if rest.starts_with(lit) => Ok(at + lit.len()),
        _ => Err(format!("expected {lit} at byte {at}")),
    }
}
