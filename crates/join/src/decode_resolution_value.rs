//! decode_resolution_value: one value pair of a resolve op read back into a ResolutionPair.
//! decode_resolution_value_tests covers the round trip through encode_resolution_value, each refusal and a name of
//! another value.

use crate::resolution_pair::ResolutionPair;
use crate::resolution_value_name::RESOLUTION_VALUE;
use gitio::Oid;

/// None when `name` does not start with RESOLUTION_VALUE: the pair is another value. Else the pair, or a refusal
/// starting with `name` when the key is empty or holds a space, the value is not `<before> <after>` with exactly one
/// space, `<before>` is neither `none` nor an object id, or `<after>` is not an object id.
pub(crate) fn decode_resolution_value(name: &str, value: &str) -> Option<Result<ResolutionPair, String>> {
    let key = name.strip_prefix(RESOLUTION_VALUE)?;
    Some(pair(key, value).map_err(|why| format!("{name}: {why}")))
}

fn pair(key: &str, value: &str) -> Result<ResolutionPair, String> {
    if key.is_empty() || key.contains(' ') {
        return Err(format!("the key {key:?} is empty or holds a space"));
    }
    let shape = || format!("the value {value:?} is not `<before> <after>` with one space");
    let (before, after) = value.split_once(' ').ok_or_else(shape)?;
    if after.contains(' ') {
        return Err(shape());
    }
    let before = match before {
        "none" => None,
        hex => Some(Oid::parse(hex).map_err(|error| format!("before: {error}"))?),
    };
    let after = Oid::parse(after).map_err(|error| format!("after: {error}"))?;
    Ok(ResolutionPair { key: key.to_string(), before, after })
}
