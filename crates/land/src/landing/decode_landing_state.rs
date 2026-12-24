use crate::landing::{LandingMember, LandingState, Resolution};
use std::path::PathBuf;
use wuji_types::{parse_json_string, ChangeId, JsonError, Oid};

const BATCH: &str = "{\"origin_at_start\":";

pub(crate) fn decode_landing_state(text: &str) -> Result<LandingState, String> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let (origin_at_start, earlier, newest, at) =
        if body.starts_with(BATCH) { batch(body)? } else { one_landing(body)? };
    let (pending, at) = if body.get(at..).is_some_and(|rest| rest.starts_with(",\"pending\":")) {
        let (pending, at) = id(body, key(body, at, "pending")?)?;
        (Some(pending), at)
    } else {
        (None, at)
    };
    if body.get(at..) != Some("}") {
        return Err(format!("expected the closing brace and the end of the text at byte {at}"));
    }
    Ok(LandingState { origin_at_start, earlier, newest, pending })
}

type Parsed = (Oid, Vec<LandingMember>, LandingMember, usize);

fn batch(body: &str) -> Result<Parsed, String> {
    let (origin_at_start, at) = id(body, BATCH.len())?;
    let at = key(body, at, "landings")?;
    let at = literal(body, at, "[")?;
    if body.get(at..).is_some_and(|rest| rest.starts_with(']')) {
        return Err(format!("expected a landing in the landings array at byte {at}: it is empty"));
    }
    let mut earlier = Vec::new();
    let (mut newest, mut at) = member(body, at)?;
    while body.get(at..).is_some_and(|rest| rest.starts_with(',')) {
        let (next, after) = member(body, at + 1)?;
        earlier.push(std::mem::replace(&mut newest, next));
        at = after;
    }
    Ok((origin_at_start, earlier, newest, literal(body, at, "]")?))
}

fn member(body: &str, at: usize) -> Result<(LandingMember, usize), String> {
    let (change_id, at) = change_id(body, literal(body, at, "{\"change_id\":")?)?;
    let (zone, at) = string(body, key(body, at, "zone")?)?;
    let (request, at) = request(body, at)?;
    let (squash, at) = id(body, key(body, at, "squash")?)?;
    let (integration, at) = id(body, key(body, at, "integration")?)?;
    let (resolution, at) = resolution(body, at)?;
    Ok((LandingMember { change_id, zone, request, squash, integration, resolution }, literal(body, at, "}")?))
}

fn one_landing(body: &str) -> Result<Parsed, String> {
    let (change_id, at) = change_id(body, literal(body, 0, "{\"change_id\":")?)?;
    let (zone, at) = string(body, key(body, at, "zone")?)?;
    let (request, at) = request(body, at)?;
    let (squash, at) = id(body, key(body, at, "squash")?)?;
    let (origin_at_start, at) = id(body, key(body, at, "origin_at_start")?)?;
    let (integration, at) = id(body, key(body, at, "integration")?)?;
    let (resolution, at) = resolution(body, at)?;
    let newest = LandingMember { change_id, zone, request, squash, integration, resolution };
    Ok((origin_at_start, Vec::new(), newest, at))
}

fn request(body: &str, at: usize) -> Result<(Option<String>, usize), String> {
    if !body.get(at..).is_some_and(|rest| rest.starts_with(",\"request\":")) {
        return Ok((None, at));
    }
    let (request, at) = string(body, key(body, at, "request")?)?;
    Ok((Some(request), at))
}

fn resolution(body: &str, at: usize) -> Result<(Option<Resolution>, usize), String> {
    if !body.get(at..).is_some_and(|rest| rest.starts_with(",\"resolution\":")) {
        return Ok((None, at));
    }
    let (commit, at) = id(body, key(body, at, "resolution")?)?;
    let mut at = literal(body, key(body, at, "resolved")?, "[")?;
    let mut paths = Vec::new();
    while !body.get(at..).is_some_and(|rest| rest.starts_with(']')) {
        let (path, next) = string(body, if paths.is_empty() { at } else { literal(body, at, ",")? })?;
        paths.push(PathBuf::from(path));
        at = next;
    }
    Ok((Some(Resolution { commit, paths }), at + 1))
}

fn literal(body: &str, at: usize, lit: &str) -> Result<usize, String> {
    match body.get(at..) {
        Some(rest) if rest.starts_with(lit) => Ok(at + lit.len()),
        _ => Err(format!("expected {lit} at byte {at}")),
    }
}

fn key(body: &str, at: usize, name: &str) -> Result<usize, String> {
    literal(body, at, &format!(",\"{name}\":"))
}

fn string(body: &str, at: usize) -> Result<(String, usize), String> {
    parse_json_string(body, literal(body, at, "\"")?).map_err(|error| match error {
        JsonError::EndOfInput => {
            format!("the landing state's text could not be read: it ends inside the string starting at byte {at}")
        }
        JsonError::Invalid(why) => format!("the landing state's text could not be read: {why}"),
    })
}

fn id(body: &str, at: usize) -> Result<(Oid, usize), String> {
    let (hex, next) = string(body, at)?;
    let oid = Oid::parse(&hex).map_err(|error| format!("at byte {at}: {error}"))?;
    Ok((oid, next))
}

fn change_id(body: &str, at: usize) -> Result<(ChangeId, usize), String> {
    let (text, next) = string(body, at)?;
    let id = ChangeId::parse(&text).map_err(|error| format!("at byte {at}: {error}"))?;
    Ok((id, next))
}
