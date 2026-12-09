//! decode_zone_replay_state: reads the text of wuji-zone-replay.json back into a ZoneReplayState.
//! decode_zone_replay_state_tests covers it with round trips through encode_zone_replay_state and a refusal per kind.
//! Why a strict reader of one layout, not a general JSON parser: only encode_zone_replay_state writes this file, so
//! text in any other layout is not a zone replay state, and a resolve must not act on it. Strings are read by oplog's
//! parse_json_string, which takes every JSON escape.

use crate::after_publish::{ZoneReplayPause, ZoneReplayState};
use gitio::Oid;
use join::MappedCommit;
use oplog::{parse_json_string, JsonError, RefMove};
use std::path::PathBuf;

/// What each reader answers: the value and the index after it, or the refusal.
type Read<T> = Result<(T, usize), String>;

/// Reads exactly the layout encode_zone_replay_state writes: one JSON object with no whitespace, its keys zone, tip,
/// origin, commit, replayed_tip, tree, files, resolved, remaining, mapped, deletes, writes, files_written, then new_tip
/// and folder_tree both or neither, and at most one trailing newline. Strings may hold any JSON escape; ids must be
/// object ids, a delete's or write's old may be null. Anything else is refused with the reason and the byte it was
/// found at.
pub(crate) fn decode_zone_replay_state(text: &str) -> Result<ZoneReplayState, String> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let (zone, at) = string(body, literal(body, 0, "{\"zone\":")?)?;
    let (tip, at) = id(body, key(body, at, "tip")?)?;
    let (origin, at) = id(body, key(body, at, "origin")?)?;
    let (commit, at) = id(body, key(body, at, "commit")?)?;
    let (replayed_tip, at) = id(body, key(body, at, "replayed_tip")?)?;
    let (tree, at) = id(body, key(body, at, "tree")?)?;
    let (files, at) = array(body, key(body, at, "files")?, path)?;
    let (resolved, at) = array(body, key(body, at, "resolved")?, path)?;
    let (remaining, at) = array(body, key(body, at, "remaining")?, id)?;
    let (mapped, at) = array(body, key(body, at, "mapped")?, mapped_commit)?;
    let (deletes, at) = array(body, key(body, at, "deletes")?, ref_move)?;
    let (writes, at) = array(body, key(body, at, "writes")?, ref_move)?;
    let at = key(body, at, "files_written")?;
    let (files_written, at) = match literal(body, at, "true") {
        Ok(after) => (true, after),
        Err(_) => (false, literal(body, at, "false").map_err(|_| format!("expected true or false at byte {at}"))?),
    };
    let ((new_tip, folder_tree), at) = if body.get(at..).is_some_and(|rest| rest.starts_with(",\"new_tip\":")) {
        let (new_tip, at) = id(body, key(body, at, "new_tip")?)?;
        let (folder_tree, at) = id(body, key(body, at, "folder_tree")?)?;
        ((Some(new_tip), Some(folder_tree)), at)
    } else {
        ((None, None), at)
    };
    if body.get(at..) != Some("}") {
        return Err(format!("expected the closing brace and the end of the text at byte {at}"));
    }
    let pause =
        ZoneReplayPause { zone, tip, origin, commit, replayed_tip, tree, files, resolved, remaining, mapped, deletes, writes };
    Ok(ZoneReplayState { pause, files_written, new_tip, folder_tree })
}

/// The array whose opening bracket is at byte `at`, each element read by `item`, and the index after its closing
/// bracket.
fn array<T>(body: &str, at: usize, item: fn(&str, usize) -> Read<T>) -> Read<Vec<T>> {
    let mut at = literal(body, at, "[")?;
    let mut items = Vec::new();
    if body.get(at..).is_some_and(|rest| rest.starts_with(']')) {
        return Ok((items, at + 1));
    }
    loop {
        let (value, next) = item(body, at)?;
        items.push(value);
        match literal(body, next, ",") {
            Ok(after) => at = after,
            Err(_) => return Ok((items, literal(body, next, "]")?)),
        }
    }
}

/// One `{"source":<hex>,"replayed":<hex>}` object.
fn mapped_commit(body: &str, at: usize) -> Read<MappedCommit> {
    let (source, at) = id(body, literal(body, at, "{\"source\":")?)?;
    let (replayed, at) = id(body, key(body, at, "replayed")?)?;
    Ok((MappedCommit { source, replayed }, literal(body, at, "}")?))
}

/// One `{"refname":<string>,"old":<hex>|null,"new":<hex>}` object.
fn ref_move(body: &str, at: usize) -> Read<RefMove> {
    let (refname, at) = string(body, literal(body, at, "{\"refname\":")?)?;
    let at = key(body, at, "old")?;
    let (old, at) = match literal(body, at, "null") {
        Ok(after) => (None, after),
        Err(_) => id(body, at).map(|(old, after)| (Some(old), after))?,
    };
    let (new, at) = id(body, key(body, at, "new")?)?;
    Ok((RefMove { refname, old, new }, literal(body, at, "}")?))
}

/// The index after `lit`, which must start at byte `at`.
fn literal(body: &str, at: usize, lit: &str) -> Result<usize, String> {
    match body.get(at..) {
        Some(rest) if rest.starts_with(lit) => Ok(at + lit.len()),
        _ => Err(format!("expected {lit} at byte {at}")),
    }
}

/// The index after `,"<name>":`, the separator and key encode_zone_replay_state writes before each value but the
/// first.
fn key(body: &str, at: usize, name: &str) -> Result<usize, String> {
    literal(body, at, &format!(",\"{name}\":"))
}

/// The string whose opening quote is at byte `at`, and the index after its closing quote.
fn string(body: &str, at: usize) -> Read<String> {
    parse_json_string(body, literal(body, at, "\"")?).map_err(|error| match error {
        JsonError::EndOfInput => {
            format!("the zone replay state's text could not be read: it ends inside the string starting at byte {at}")
        }
        JsonError::Invalid(why) => format!("the zone replay state's text could not be read: {why}"),
    })
}

fn path(body: &str, at: usize) -> Read<PathBuf> {
    string(body, at).map(|(text, next)| (PathBuf::from(text), next))
}

fn id(body: &str, at: usize) -> Read<Oid> {
    let (hex, next) = string(body, at)?;
    let oid = Oid::parse(&hex).map_err(|error| format!("at byte {at}: {error}"))?;
    Ok((oid, next))
}
