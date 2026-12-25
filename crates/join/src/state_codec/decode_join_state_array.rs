//! decode_join_state_array: reads one JSON array of wuji-join.json, each item by the reader it is given.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::state_codec::decode_join_state_literal::decode_join_state_literal;

/// Reads one item at a byte offset: the value and the offset after it.
type ItemReader<T> = fn(&str, usize) -> Result<(T, usize), String>;

/// `[]`, or `[` then items separated by `,` then `]`, each item read by `item`.
pub(crate) fn decode_join_state_array<T>(
    body: &str,
    at: usize,
    item: ItemReader<T>,
) -> Result<(Vec<T>, usize), String> {
    let mut at = decode_join_state_literal(body, at, "[")?;
    let mut items = Vec::new();
    if let Ok(end) = decode_join_state_literal(body, at, "]") {
        return Ok((items, end));
    }
    loop {
        let (value, next) = item(body, at)?;
        items.push(value);
        if let Ok(end) = decode_join_state_literal(body, next, "]") {
            return Ok((items, end));
        }
        at = decode_join_state_literal(body, next, ",")?;
    }
}
