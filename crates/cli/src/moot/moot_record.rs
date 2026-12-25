//! moot_record: the JSON record the MOOT-aware mode hands MOOT for one answer (SPEC-cli 01, "The MOOT-aware mode",
//! "The record").

use std::path::Path;

use wuji_types::write_json_string;

use super::{moot_kind_word, RecordParts};
use crate::json::write_json_strings;
use crate::report::{fill_next_words, Report};

/// One compact JSON object on one line, no newline, members in order: ccwuji, time, kinds (their words), verb,
/// outcome, exit, repo, folder, zone, request, actor, why (the report's first line), owner, next, paths, paths_more,
/// ops ([{"op","closed"}]) and session; a member with no value is null. Strings are escaped by
/// oplog::write_json_string, as render_json does, and next has its marked words raw, as render_json writes it.
pub fn moot_record(parts: &RecordParts, report: &Report) -> String {
    let facts = &parts.facts;
    let path_text = |path: Option<&Path>| path.map(|path| path.display().to_string());
    let mut out = String::from("{\"ccwuji\":");
    write_json_string(&mut out, &parts.version);
    text_member(&mut out, "time", Some(&parts.time));
    out.push_str(",\"kinds\":");
    let words: Vec<String> = parts.kinds.iter().map(|kind| moot_kind_word(*kind).to_string()).collect();
    write_json_strings(&mut out, &words);
    text_member(&mut out, "verb", Some(&report.verb));
    text_member(&mut out, "outcome", Some(&report.outcome));
    out.push_str(&format!(",\"exit\":{}", report.exit as i32));
    text_member(&mut out, "repo", path_text(facts.repo.as_deref()).as_deref());
    text_member(&mut out, "folder", path_text(facts.folder.as_deref()).as_deref());
    text_member(&mut out, "zone", facts.zone.as_deref());
    text_member(&mut out, "request", facts.request.as_deref());
    text_member(&mut out, "actor", Some(&facts.actor));
    text_member(&mut out, "why", report.lines.first().map(String::as_str));
    text_member(&mut out, "owner", report.owner.as_deref());
    text_member(&mut out, "next", Some(&fill_next_words(&report.next, str::to_string)));
    out.push_str(",\"paths\":");
    write_json_strings(&mut out, &parts.paths);
    out.push_str(&format!(",\"paths_more\":{},\"ops\":[", parts.paths_more));
    for (index, (op, closed)) in parts.ops.iter().enumerate() {
        out.push_str(if index > 0 { ",{\"op\":" } else { "{\"op\":" });
        write_json_string(&mut out, op);
        text_member(&mut out, "closed", Some(closed));
        out.push('}');
    }
    out.push(']');
    text_member(&mut out, "session", parts.session.as_deref());
    out.push('}');
    out
}

/// `,"<name>":` then `value` as a JSON string, or null.
fn text_member(out: &mut String, name: &str, value: Option<&str>) {
    out.push_str(&format!(",\"{name}\":"));
    match value {
        Some(value) => write_json_string(out, value),
        None => out.push_str("null"),
    }
}
