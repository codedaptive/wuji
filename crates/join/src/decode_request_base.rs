//! decode_request_base: reads the text encode_request_base writes back into a RequestBase.
//! decode_request_base_tests covers hand-written texts, a round trip through encode_request_base and each refusal.
//! Why strict: only encode_request_base writes these values, so a text with other members, members in another
//! order, or a partner's request anywhere but between its zone and tip, is not a base join recorded, and the cli must
//! not put a folder record's base back from it.

use crate::partner::Partner;
use crate::request_base::RequestBase;
use gitio::Oid;
use oplog::{parse_json, JsonError, JsonValue};

/// One JSON object with exactly the members base then partners: base an object id as a string, partners an array of
/// objects with exactly the members zone then tip, or zone then request then tip (zone and request strings, tip an
/// object id as a string). Whitespace between tokens is allowed, as parse_json reads it. Anything else is refused
/// with the reason, naming the member or partner.
pub(crate) fn decode_request_base(text: &str) -> Result<RequestBase, String> {
    let value = parse_json(text).map_err(|error| match error {
        JsonError::EndOfInput => "the text ends before the base is complete".to_string(),
        JsonError::Invalid(why) => format!("the text is not JSON: {why}"),
    })?;
    let [base, partners] = members(value, "the base", ["base", "partners"])?;
    let base = id(base, "base")?;
    let JsonValue::Array(partners) = partners else {
        return Err("partners is not an array".to_string());
    };
    let partners = partners.into_iter().enumerate().map(|(i, item)| partner(item, i)).collect::<Result<_, _>>()?;
    Ok(RequestBase { base, partners })
}

/// Partner `i` of the array: exactly `{"zone":<string>,"tip":"<hex>"}`, or with `"request":<string>` between zone
/// and tip. An object of three members is held to the request layout, any other to the zone layout.
fn partner(value: JsonValue, i: usize) -> Result<Partner, String> {
    let what = format!("partner {i}");
    let (zone, request, tip) = if matches!(&value, JsonValue::Object(pairs) if pairs.len() == 3) {
        let [zone, request, tip] = members(value, &what, ["zone", "request", "tip"])?;
        let JsonValue::String(request) = request else {
            return Err(format!("{what}'s request is not a string"));
        };
        (zone, Some(request), tip)
    } else {
        let [zone, tip] = members(value, &what, ["zone", "tip"])?;
        (zone, None, tip)
    };
    let JsonValue::String(zone) = zone else {
        return Err(format!("{what}'s zone is not a string"));
    };
    Ok(Partner { zone, request, tip: id(tip, &format!("{what}'s tip"))? })
}

/// The values of an object with exactly the members `names`, in that order; `what` names the object.
fn members<const N: usize>(value: JsonValue, what: &str, names: [&str; N]) -> Result<[JsonValue; N], String> {
    let refusal = || format!("{what} is not an object with exactly the members {}", names.join(" then "));
    let JsonValue::Object(pairs) = value else {
        return Err(refusal());
    };
    if pairs.iter().zip(names).any(|((name, _), expected)| name != expected) {
        return Err(refusal());
    }
    // A count other than N fails the conversion.
    <[JsonValue; N]>::try_from(pairs.into_iter().map(|(_, value)| value).collect::<Vec<_>>()).map_err(|_| refusal())
}

/// A string holding an object id; `what` names the member.
fn id(value: JsonValue, what: &str) -> Result<Oid, String> {
    let JsonValue::String(hex) = value else {
        return Err(format!("{what} is not a string"));
    };
    Oid::parse(&hex).map_err(|_| format!("{what} {hex:?} is not a git object id"))
}
