//! save_message: a save commit's message before its trailers.

use wuji_types::sentence_refusal;
use wuji_types::SnapshotError;

pub(crate) fn save_message(sentence: &str) -> Result<String, SnapshotError> {
    match sentence_refusal(sentence) {
        Some(reason) => Err(SnapshotError::BadSentence { reason: reason.to_string() }),
        None => Ok(format!("{sentence}\n")),
    }
}
