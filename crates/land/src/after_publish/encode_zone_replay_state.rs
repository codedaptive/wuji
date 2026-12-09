//! encode_zone_replay_state: a ZoneReplayState as the text of wuji-zone-replay.json. encode_zone_replay_state_tests
//! covers it; decode_zone_replay_state_tests reads its text back.

use crate::after_publish::{encode_zone_replay_pause, ZoneReplayState};
use std::fmt::Write;
use std::path::PathBuf;

/// encode_zone_replay_pause's text for the state's pause with, before its closing brace, `,"files_written":` true or
/// false, then `,"new_tip":<hex>` only when new_tip is Some, then `,"folder_tree":<hex>` only when folder_tree is Some;
/// one line ending in `}` and a newline. A path that is not UTF-8 is the error, as encode_zone_replay_pause answers it.
pub(crate) fn encode_zone_replay_state(state: &ZoneReplayState) -> Result<String, PathBuf> {
    let pause = encode_zone_replay_pause(&state.pause)?;
    let mut out = pause.strip_suffix("}\n").unwrap_or(&pause).to_string();
    // Writing to a String cannot fail. Ids are hex, so they need no escaping.
    let _ = write!(out, ",\"files_written\":{}", state.files_written);
    if let Some(new_tip) = &state.new_tip {
        let _ = write!(out, ",\"new_tip\":\"{new_tip}\"");
    }
    if let Some(folder_tree) = &state.folder_tree {
        let _ = write!(out, ",\"folder_tree\":\"{folder_tree}\"");
    }
    out.push_str("}\n");
    Ok(out)
}
