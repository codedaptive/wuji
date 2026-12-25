//! decode_join_state_partner: reads one partner object of wuji-join.json into a Partner.
//! No unit test: decode_join_state_tests covers it through decode_join_state.

use crate::state_codec::decode_join_state_id::decode_join_state_id;
use crate::state_codec::decode_join_state_key::decode_join_state_key;
use crate::state_codec::decode_join_state_literal::decode_join_state_literal;
use crate::state_codec::decode_join_state_string::decode_join_state_string;
use wuji_types::Partner;

/// Exactly `{"zone":<string>,"tip":"<hex>"}`, with `"request":<string>` between zone and tip for a request partner.
pub(crate) fn decode_join_state_partner(body: &str, at: usize) -> Result<(Partner, usize), String> {
    let (zone, at) = decode_join_state_string(body, decode_join_state_literal(body, at, "{\"zone\":")?)?;
    let (request, at) = match decode_join_state_key(body, at, "request") {
        Ok(at) => decode_join_state_string(body, at).map(|(request, next)| (Some(request), next))?,
        Err(_) => (None, at),
    };
    let (tip, at) = decode_join_state_id(body, decode_join_state_key(body, at, "tip")?)?;
    Ok((Partner { zone, request, tip }, decode_join_state_literal(body, at, "}")?))
}
