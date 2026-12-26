use std::path::Path;

use wuji_types::write_json_string;

use super::{FolderHolds, JoinedAnswer};
use crate::report::plain_next_words;

pub fn holds_json(path: &Path, holds: &FolderHolds) -> String {
    let mut out = String::from("{\"path\":");
    write_json_string(&mut out, &path.display().to_string());
    let joined = match holds.joined {
        JoinedAnswer::Joined => "true",
        JoinedAnswer::NotJoined => "false",
        JoinedAnswer::ZoneFolder | JoinedAnswer::Unknown(_) => "null",
    };
    out.push_str(&format!(
        ",\"tracked\":{},\"untracked\":{},\"joined\":{joined},\"no_joined_answer\":",
        holds.unsaved.tracked, holds.unsaved.untracked
    ));
    match &holds.joined {
        JoinedAnswer::Joined | JoinedAnswer::NotJoined => out.push_str("null"),
        JoinedAnswer::ZoneFolder => write_json_string(&mut out, "a zone folder"),
        JoinedAnswer::Unknown(reason) => write_json_string(&mut out, &plain_next_words(reason)),
    }
    out.push('}');
    out
}
