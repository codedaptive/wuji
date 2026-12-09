//! decode_join_state: reads the text of wuji-join.json back into a JoinState. decode_join_state_tests covers a
//! hand-written text, an escape encode_join_state never writes, a text with and without the base keys, the base
//! before keys and the resolutions key, a request partner in each base, a round trip through encode_join_state, and
//! each refusal, a text missing all_files or folder_tree and a bad or empty resolutions array included.
//! Why a strict reader of one layout, not a general JSON parser: only encode_join_state writes this file, so text
//! in any other layout is not a state join wrote, and resolve must not act on it. Strings are read by oplog's
//! parse_json_string, which takes every JSON escape.
//! Longer than 150 lines: the reader of each key shares this file's private byte-offset helpers (literal, key,
//! string, array), so it cannot move to a file of its own without copying them.

use crate::decode_resolution_value::decode_resolution_value;
use crate::join_state::JoinState;
use crate::partner::Partner;
use crate::request_base::RequestBase;
use crate::resolution_pair::ResolutionPair;
use crate::resolution_value_name::RESOLUTION_VALUE;
use gitio::Oid;
use oplog::{parse_json_string, JsonError};
use std::path::PathBuf;

/// Reads exactly the layout encode_join_state writes: one JSON object with no whitespace, its 12 keys in
/// encode_join_state's order, then the base and partners keys or none (a plain join's state), then the base_before
/// and partners_before keys or none, then the resolutions key with at least one entry or none, and at most one
/// trailing newline. Strings may hold any JSON escape; ids must be
/// valid object ids. Anything else is refused with the reason and the byte it was found at.
pub(crate) fn decode_join_state(text: &str) -> Result<JoinState, String> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let (request_ref, at) = string(body, literal(body, 0, "{\"request_ref\":")?)?;
    let (request_tip, at) = id(body, key(body, at, "request_tip")?)?;
    let (onto, at) = id(body, key(body, at, "onto")?)?;
    let (replayed_tip, at) = id(body, key(body, at, "replayed_tip")?)?;
    let (commit, at) = id(body, key(body, at, "commit")?)?;
    let (tree, at) = id(body, key(body, at, "tree")?)?;
    let (remaining, at) = array(body, key(body, at, "remaining")?, id)?;
    let (files, at) = array(body, key(body, at, "files")?, path)?;
    let (all_files, at) = array(body, key(body, at, "all_files")?, path)?;
    let (files_written, at) = flag(body, key(body, at, "files_written")?)?;
    let (rebased_to, at) = optional_id(body, key(body, at, "rebased_to")?)?;
    let (folder_tree, at) = optional_id(body, key(body, at, "folder_tree")?)?;
    let (base, at) = optional_base(body, at, ("base", "partners"))?;
    let (base_before, at) = optional_base(body, at, ("base_before", "partners_before"))?;
    let (resolutions, at) = optional_resolutions(body, at)?;
    if body.get(at..) != Some("}") {
        return Err(format!("expected the closing brace and the end of the text at byte {at}"));
    }
    Ok(JoinState {
        request_ref,
        request_tip,
        onto,
        replayed_tip,
        commit,
        tree,
        remaining,
        files,
        all_files,
        files_written,
        rebased_to,
        folder_tree,
        base,
        base_before,
        resolutions,
    })
}

/// `,"<base key>":"<hex>","<partners key>":[...]` when the base key comes next; else None, `at` unmoved.
fn optional_base(
    body: &str,
    at: usize,
    (base_key, partners_key): (&str, &str),
) -> Result<(Option<RequestBase>, usize), String> {
    let Ok(at_base) = key(body, at, base_key) else {
        return Ok((None, at));
    };
    let (base, at) = id(body, at_base)?;
    let (partners, at) = array(body, key(body, at, partners_key)?, partner)?;
    Ok((Some(RequestBase { base, partners }), at))
}

/// `,"resolutions":[...]` with at least one entry when the key comes next (encode_join_state writes no empty list);
/// else an empty list, `at` unmoved.
fn optional_resolutions(body: &str, at: usize) -> Result<(Vec<ResolutionPair>, usize), String> {
    let Ok(at) = key(body, at, "resolutions") else {
        return Ok((Vec::new(), at));
    };
    if literal(body, at, "[]").is_ok() {
        return Err(format!("expected a resolution in the resolutions array at byte {at}: it is empty"));
    }
    array(body, at, resolution)
}

/// One string `<key> <before> <after>`, split at its first space and read as the value pair `resolution <key>`.
fn resolution(body: &str, at: usize) -> Result<(ResolutionPair, usize), String> {
    let (text, next) = string(body, at)?;
    let (key, value) = text.split_once(' ').unwrap_or((&text, ""));
    let name = format!("{RESOLUTION_VALUE}{key}");
    let pair = decode_resolution_value(&name, value).unwrap_or_else(|| Err(format!("{name}: not a resolution")));
    pair.map(|pair| (pair, next)).map_err(|why| format!("at byte {at}: {why}"))
}

/// Exactly `{"zone":<string>,"tip":"<hex>"}`, with `"request":<string>` between zone and tip for a request partner.
fn partner(body: &str, at: usize) -> Result<(Partner, usize), String> {
    let (zone, at) = string(body, literal(body, at, "{\"zone\":")?)?;
    let (request, at) = match key(body, at, "request") {
        Ok(at) => string(body, at).map(|(request, next)| (Some(request), next))?,
        Err(_) => (None, at),
    };
    let (tip, at) = id(body, key(body, at, "tip")?)?;
    Ok((Partner { zone, request, tip }, literal(body, at, "}")?))
}

/// The index after `lit`, which must start at byte `at`.
fn literal(body: &str, at: usize, lit: &str) -> Result<usize, String> {
    match body.get(at..) {
        Some(rest) if rest.starts_with(lit) => Ok(at + lit.len()),
        _ => Err(format!("expected {lit} at byte {at}")),
    }
}

/// The index after `,"<name>":`, the separator and key encode_join_state writes before each value but the first.
fn key(body: &str, at: usize, name: &str) -> Result<usize, String> {
    literal(body, at, &format!(",\"{name}\":"))
}

/// The string whose opening quote is at byte `at`, and the index after its closing quote.
fn string(body: &str, at: usize) -> Result<(String, usize), String> {
    parse_json_string(body, literal(body, at, "\"")?).map_err(|error| match error {
        JsonError::EndOfInput => {
            format!("the state file's text could not be read: it ends inside the string starting at byte {at}")
        }
        JsonError::Invalid(why) => format!("the state file's text could not be read: {why}"),
    })
}

fn id(body: &str, at: usize) -> Result<(Oid, usize), String> {
    let (hex, next) = string(body, at)?;
    let oid = Oid::parse(&hex).map_err(|error| format!("at byte {at}: {error}"))?;
    Ok((oid, next))
}

fn path(body: &str, at: usize) -> Result<(PathBuf, usize), String> {
    string(body, at).map(|(text, next)| (PathBuf::from(text), next))
}

/// Reads one item at a byte offset: the value and the offset after it.
type ItemReader<T> = fn(&str, usize) -> Result<(T, usize), String>;

/// `[]`, or `[` then items separated by `,` then `]`, each item read by `item`.
fn array<T>(body: &str, at: usize, item: ItemReader<T>) -> Result<(Vec<T>, usize), String> {
    let mut at = literal(body, at, "[")?;
    let mut items = Vec::new();
    if let Ok(end) = literal(body, at, "]") {
        return Ok((items, end));
    }
    loop {
        let (value, next) = item(body, at)?;
        items.push(value);
        if let Ok(end) = literal(body, next, "]") {
            return Ok((items, end));
        }
        at = literal(body, next, ",")?;
    }
}

fn flag(body: &str, at: usize) -> Result<(bool, usize), String> {
    let read = |word, value| literal(body, at, word).map(|next| (value, next));
    read("true", true).or_else(|_| read("false", false)).map_err(|_| format!("expected true or false at byte {at}"))
}

fn optional_id(body: &str, at: usize) -> Result<(Option<Oid>, usize), String> {
    match literal(body, at, "null") {
        Ok(next) => Ok((None, next)),
        Err(_) => id(body, at).map(|(oid, next)| (Some(oid), next)),
    }
}
