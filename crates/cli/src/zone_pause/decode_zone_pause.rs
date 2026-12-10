//! decode_zone_pause: the keys the cli needs from the text of wuji-zone-replay.json. land keeps its own strict reader
//! private, so the cli reads the file with oplog's parse_json and takes only commit, origin, files and files_written,
//! whatever else land writes beside them.

use std::path::{Path, PathBuf};

use gitio::Oid;
use oplog::{parse_json, JsonError, JsonValue};

use super::PausedZone;

/// The pause in `text` for the zone folder `folder`: one JSON object whose commit and origin are object ids, files
/// an array of strings and files_written a boolean; where a key appears twice the first is taken. Anything else is
/// the error, saying why.
pub(crate) fn decode_zone_pause(text: &str, folder: &Path) -> Result<PausedZone, String> {
    let value = parse_json(text).map_err(|error| match error {
        JsonError::EndOfInput => "it ends before its JSON is complete".to_string(),
        JsonError::Invalid(why) => format!("it is not JSON: {why}"),
    })?;
    let JsonValue::Object(pairs) = value else {
        return Err("it is not an object".to_string());
    };
    let member = |key: &str| {
        pairs.iter().find(|(name, _)| name == key).map(|(_, value)| value).ok_or_else(|| format!("it has no \"{key}\""))
    };
    let id = |key: &str| match member(key)? {
        JsonValue::String(text) => Oid::parse(text).map_err(|_| format!("its \"{key}\" is not an object id")),
        _ => Err(format!("its \"{key}\" is not a string")),
    };
    let JsonValue::Array(items) = member("files")? else {
        return Err("its \"files\" is not an array".to_string());
    };
    let files = items
        .iter()
        .map(|item| match item {
            JsonValue::String(path) => Ok(PathBuf::from(path)),
            _ => Err("its \"files\" holds an item that is not a string".to_string()),
        })
        .collect::<Result<_, _>>()?;
    let JsonValue::Bool(files_written) = member("files_written")? else {
        return Err("its \"files_written\" is not true or false".to_string());
    };
    Ok(PausedZone {
        folder: folder.to_path_buf(),
        commit: id("commit")?,
        origin: id("origin")?,
        files,
        files_written: *files_written,
    })
}
