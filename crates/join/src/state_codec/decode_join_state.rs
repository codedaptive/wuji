//! decode_join_state: reads the text of wuji-join.json back into a JoinState. decode_join_state_tests covers a
//! hand-written text, an escape encode_join_state never writes, a text with and without the base keys, the base
//! before keys and the resolutions key, a request partner in each base, a round trip through encode_join_state, and
//! each refusal, a text missing all_files or folder_tree and a bad or empty resolutions array included.
//! Why a strict reader of one layout, not a general JSON parser: only encode_join_state writes this file, so text
//! in any other layout is not a state join wrote, and resolve must not act on it. Strings are read by oplog's
//! parse_json_string, which takes every JSON escape. The byte-offset readers it calls live in the
//! decode_join_state_* files, one each.

use crate::state_codec::decode_join_state_array::decode_join_state_array;
use crate::state_codec::decode_join_state_flag::decode_join_state_flag;
use crate::state_codec::decode_join_state_id::decode_join_state_id;
use crate::state_codec::decode_join_state_key::decode_join_state_key;
use crate::state_codec::decode_join_state_literal::decode_join_state_literal;
use crate::state_codec::decode_join_state_optional_base::decode_join_state_optional_base;
use crate::state_codec::decode_join_state_optional_id::decode_join_state_optional_id;
use crate::state_codec::decode_join_state_path::decode_join_state_path;
use crate::state_codec::decode_join_state_resolutions::decode_join_state_resolutions;
use crate::state_codec::decode_join_state_string::decode_join_state_string;
use crate::join_state::JoinState;

/// Reads exactly the layout encode_join_state writes: one JSON object with no whitespace, its 12 keys in
/// encode_join_state's order, then the base and partners keys or none (a plain join's state), then the base_before
/// and partners_before keys or none, then the resolutions key with at least one entry or none, and at most one
/// trailing newline. Strings may hold any JSON escape; ids must be
/// valid object ids. Anything else is refused with the reason and the byte it was found at.
pub(crate) fn decode_join_state(text: &str) -> Result<JoinState, String> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let (request_ref, at) = decode_join_state_string(body, decode_join_state_literal(body, 0, "{\"request_ref\":")?)?;
    let (request_tip, at) = decode_join_state_id(body, decode_join_state_key(body, at, "request_tip")?)?;
    let (onto, at) = decode_join_state_id(body, decode_join_state_key(body, at, "onto")?)?;
    let (replayed_tip, at) = decode_join_state_id(body, decode_join_state_key(body, at, "replayed_tip")?)?;
    let (commit, at) = decode_join_state_id(body, decode_join_state_key(body, at, "commit")?)?;
    let (tree, at) = decode_join_state_id(body, decode_join_state_key(body, at, "tree")?)?;
    let (remaining, at) =
        decode_join_state_array(body, decode_join_state_key(body, at, "remaining")?, decode_join_state_id)?;
    let (files, at) = decode_join_state_array(body, decode_join_state_key(body, at, "files")?, decode_join_state_path)?;
    let (all_files, at) =
        decode_join_state_array(body, decode_join_state_key(body, at, "all_files")?, decode_join_state_path)?;
    let (files_written, at) = decode_join_state_flag(body, decode_join_state_key(body, at, "files_written")?)?;
    let (rebased_to, at) = decode_join_state_optional_id(body, decode_join_state_key(body, at, "rebased_to")?)?;
    let (folder_tree, at) = decode_join_state_optional_id(body, decode_join_state_key(body, at, "folder_tree")?)?;
    let (base, at) = decode_join_state_optional_base(body, at, ("base", "partners"))?;
    let (base_before, at) = decode_join_state_optional_base(body, at, ("base_before", "partners_before"))?;
    let (resolutions, at) = decode_join_state_resolutions(body, at)?;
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
