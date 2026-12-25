//! decode_join_state_optional_base: reads the optional base and partners keys of wuji-join.json into a RequestBase.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::state_codec::decode_join_state_array::decode_join_state_array;
use crate::state_codec::decode_join_state_id::decode_join_state_id;
use crate::state_codec::decode_join_state_key::decode_join_state_key;
use crate::state_codec::decode_join_state_partner::decode_join_state_partner;
use wuji_types::RequestBase;

/// `,"<base key>":"<hex>","<partners key>":[...]` when the base key comes next; else None, `at` unmoved.
pub(crate) fn decode_join_state_optional_base(
    body: &str,
    at: usize,
    (base_key, partners_key): (&str, &str),
) -> Result<(Option<RequestBase>, usize), String> {
    let Ok(at_base) = decode_join_state_key(body, at, base_key) else {
        return Ok((None, at));
    };
    let (base, at) = decode_join_state_id(body, at_base)?;
    let (partners, at) =
        decode_join_state_array(body, decode_join_state_key(body, at, partners_key)?, decode_join_state_partner)?;
    Ok((Some(RequestBase { base, partners }), at))
}
