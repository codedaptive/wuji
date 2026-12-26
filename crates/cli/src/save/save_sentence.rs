use std::path::PathBuf;

use wuji_types::{sentence_refusal, SnapshotError};

use super::save_error_report;
use verbs::args::{usage_report, UsageError};
use verbs::report::{Holder, Report};

pub fn save_sentence(rest: &[String], json: bool) -> Result<(&str, Vec<PathBuf>), Report> {
    let (mut words, mut named) = (Vec::new(), Vec::new());
    let mut rest = rest.iter();
    while let Some(word) = rest.next() {
        let value = match (word.as_str(), word.strip_prefix("--path=")) {
            ("--path", _) => rest.next().map(String::as_str),
            (_, Some(value)) => Some(value),
            _ => {
                words.push(word.as_str());
                continue;
            }
        };
        let reason = match value {
            None | Some("") => "--path needs a path".to_string(),
            Some(value) if value.starts_with('-') => format!("--path needs a path, not {value:?}"),
            Some(value) => {
                named.push(PathBuf::from(value));
                continue;
            }
        };
        return Err(usage_report(&UsageError { verb: Some("save".to_string()), reason, json }));
    }
    let reason = match words[..] {
        [sentence] => match sentence_refusal(sentence) {
            None => return Ok((sentence, named)),
            Some(reason) => reason,
        },
        _ => "save takes one sentence, quoted as one argument",
    };
    Err(save_error_report(&SnapshotError::BadSentence { reason: reason.to_string() }, Holder::Request))
}
