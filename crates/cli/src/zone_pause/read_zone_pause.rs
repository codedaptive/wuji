//! read_zone_pause: a zone folder's pause, read from its git dir.
//! No sibling test: it reads a real file; decode_zone_pause_tests covers the decoding of its text.

use std::io::ErrorKind;
use std::path::Path;

use super::{decode_zone_pause, PausedZone, ZONE_PAUSE_FILE};

/// The pause in `<git_dir>/wuji-zone-replay.json` for the zone folder `folder`; Ok(None) when there is no such file.
/// A file that cannot be read, or whose text decode_zone_pause refuses, is the error, naming the file.
pub(crate) fn read_zone_pause(git_dir: &Path, folder: &Path) -> Result<Option<PausedZone>, String> {
    let path = git_dir.join(ZONE_PAUSE_FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("the zone replay pause {} cannot be read: {error}", path.display())),
    };
    decode_zone_pause(&text, folder)
        .map(Some)
        .map_err(|why| format!("the zone replay pause {} cannot be read: {why}", path.display()))
}
