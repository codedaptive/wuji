//! decode_zone_pause: the commit, origin, files and files_written of wuji-zone-replay.json texts in land's layout
//! (land/src/after_publish/encode_zone_replay_pause.rs and encode_zone_replay_state.rs), written out by hand; and
//! the refusal of a text missing or mistyping one of them.
//! Unit tests: decode_zone_pause is pure.

use std::path::{Path, PathBuf};

use gitio::Oid;

use super::{decode_zone_pause, PausedZone};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// A text as land writes it, with `commit` at commit, `origin` at origin, `files` at files and `tail` after the
/// writes array (files_written and, after a move, new_tip and folder_tree).
fn land_text(commit: &str, origin: &str, files: &str, tail: &str) -> String {
    format!(
        "{{\"zone\":\"a\",\"tip\":\"{A}\",\"origin\":\"{origin}\",\"commit\":\"{commit}\",\"replayed_tip\":\"{A}\",\
         \"tree\":\"{A}\",\"files\":{files},\"resolved\":[\"src/done.rs\"],\"remaining\":[\"{A}\"],\
         \"mapped\":[{{\"source\":\"{A}\",\"replayed\":\"{A}\"}}],\
         \"deletes\":[{{\"refname\":\"refs/heads/zone/a\",\"old\":null,\"new\":\"{A}\"}}],\"writes\":[]{tail}}}\n"
    )
}

#[test]
fn decode_zone_pause_takes_the_four_keys_or_says_why_not() {
    let folder = Path::new("/w/zone-a");
    let paused = |files: &[&str], files_written| PausedZone {
        folder: PathBuf::from("/w/zone-a"),
        commit: Oid::parse(B).expect("an id"),
        origin: Oid::parse(C).expect("an id"),
        files: files.iter().map(PathBuf::from).collect(),
        files_written,
    };
    let rows: Vec<(&str, String, Result<PausedZone, String>)> = vec![
        (
            "first pause",
            land_text(B, C, "[\"src/a.rs\",\"docs/\\\"q\\\".md\"]", ",\"files_written\":false"),
            Ok(paused(&["src/a.rs", "docs/\"q\".md"], false)),
        ),
        (
            "after a move",
            land_text(B, C, "[]", &format!(",\"files_written\":true,\"new_tip\":\"{A}\",\"folder_tree\":\"{A}\"")),
            Ok(paused(&[], true)),
        ),
        ("no files_written", land_text(B, C, "[]", ""), Err("it has no \"files_written\"".to_string())),
        (
            "commit not an id",
            land_text("zz", C, "[]", ",\"files_written\":false"),
            Err("its \"commit\" is not an object id".to_string()),
        ),
        (
            "files not an array",
            land_text(B, C, "\"src/a.rs\"", ",\"files_written\":false"),
            Err("its \"files\" is not an array".to_string()),
        ),
        (
            "a file not a string",
            land_text(B, C, "[7]", ",\"files_written\":false"),
            Err("its \"files\" holds an item that is not a string".to_string()),
        ),
        (
            "files_written not a boolean",
            land_text(B, C, "[]", ",\"files_written\":\"no\""),
            Err("its \"files_written\" is not true or false".to_string()),
        ),
        (
            "no origin",
            format!("{{\"commit\":\"{B}\",\"files\":[],\"files_written\":false}}"),
            Err("it has no \"origin\"".to_string()),
        ),
        ("not an object", "[]".to_string(), Err("it is not an object".to_string())),
        ("torn", "{\"commit\":".to_string(), Err("it ends before its JSON is complete".to_string())),
    ];
    for (name, text, expected) in rows {
        assert_eq!(decode_zone_pause(&text, folder), expected, "{name}");
    }
}
