//! encode_zone_replay_pause: a ZoneReplayPause as the start of the text of wuji-zone-replay.json (encode_zone_replay_state
//! adds the rest). encode_zone_replay_pause_tests covers the layout with empty and filled arrays, string escapes and
//! the refusal of a non-UTF-8 path;
//! tests/after_publish_zit (pausing.rs) checks the text pause_zone_replay writes.

use crate::after_publish::ZoneReplayPause;
use oplog::{write_json_string, RefMove};
use std::fmt::Write;
use std::path::PathBuf;

/// One JSON object with no whitespace and a trailing newline, its keys in the order zone, tip, origin, commit,
/// replayed_tip, tree, files, resolved, remaining, mapped, deletes, writes: zone, files and resolved as JSON strings, ids as hex
/// strings, mapped as `{"source":<hex>,"replayed":<hex>}` objects, deletes and writes as
/// `{"refname":<string>,"old":<hex>|null,"new":<hex>}` objects, every array in the pause's order. A path in files
/// or resolved that is not UTF-8 cannot be written without loss, so the first such path is returned as the error.
pub(crate) fn encode_zone_replay_pause(pause: &ZoneReplayPause) -> Result<String, PathBuf> {
    let mut out = String::from("{\"zone\":");
    write_json_string(&mut out, &pause.zone);
    let ids = [
        ("tip", &pause.tip),
        ("origin", &pause.origin),
        ("commit", &pause.commit),
        ("replayed_tip", &pause.replayed_tip),
        ("tree", &pause.tree),
    ];
    // Writing to a String cannot fail, here and below. Ids are hex, so they need no escaping.
    for (name, id) in ids {
        let _ = write!(out, ",\"{name}\":\"{id}\"");
    }
    out.push_str(",\"files\":");
    write_paths(&mut out, &pause.files)?;
    out.push_str(",\"resolved\":");
    write_paths(&mut out, &pause.resolved)?;
    out.push_str(",\"remaining\":[");
    for (i, id) in pause.remaining.iter().enumerate() {
        let _ = write!(out, "{}\"{id}\"", separator(i));
    }
    out.push_str("],\"mapped\":[");
    for (i, mapped) in pause.mapped.iter().enumerate() {
        let _ = write!(out, "{}{{\"source\":\"{}\",\"replayed\":\"{}\"}}", separator(i), mapped.source, mapped.replayed);
    }
    out.push_str("],\"deletes\":");
    write_moves(&mut out, &pause.deletes);
    out.push_str(",\"writes\":");
    write_moves(&mut out, &pause.writes);
    out.push_str("}\n");
    Ok(out)
}

/// `paths` as a JSON array of strings; the first path that is not UTF-8 is the error.
fn write_paths(out: &mut String, paths: &[PathBuf]) -> Result<(), PathBuf> {
    out.push('[');
    for (i, path) in paths.iter().enumerate() {
        out.push_str(separator(i));
        write_json_string(out, path.to_str().ok_or_else(|| path.clone())?);
    }
    out.push(']');
    Ok(())
}

/// `moves` as a JSON array of `{"refname":<string>,"old":<hex>|null,"new":<hex>}` objects.
fn write_moves(out: &mut String, moves: &[RefMove]) {
    out.push('[');
    for (i, step) in moves.iter().enumerate() {
        out.push_str(separator(i));
        out.push_str("{\"refname\":");
        write_json_string(out, &step.refname);
        let _ = match &step.old {
            Some(old) => write!(out, ",\"old\":\"{old}\""),
            None => write!(out, ",\"old\":null"),
        };
        let _ = write!(out, ",\"new\":\"{}\"}}", step.new);
    }
    out.push(']');
}

/// The comma before every array element after the first.
fn separator(index: usize) -> &'static str {
    if index > 0 { "," } else { "" }
}
