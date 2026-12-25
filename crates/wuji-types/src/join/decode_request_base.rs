use crate::Partner;
use crate::RequestBase;
use crate::{parse_json, JsonError, JsonValue, Oid};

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

fn members<const N: usize>(value: JsonValue, what: &str, names: [&str; N]) -> Result<[JsonValue; N], String> {
    let refusal = || format!("{what} is not an object with exactly the members {}", names.join(" then "));
    let JsonValue::Object(pairs) = value else {
        return Err(refusal());
    };
    if pairs.iter().zip(names).any(|((name, _), expected)| name != expected) {
        return Err(refusal());
    }
    <[JsonValue; N]>::try_from(pairs.into_iter().map(|(_, value)| value).collect::<Vec<_>>()).map_err(|_| refusal())
}

fn id(value: JsonValue, what: &str) -> Result<Oid, String> {
    let JsonValue::String(hex) = value else {
        return Err(format!("{what} is not a string"));
    };
    Oid::parse(&hex).map_err(|_| format!("{what} {hex:?} is not a git object id"))
}
