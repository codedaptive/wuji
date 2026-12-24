use std::path::PathBuf;

use crate::args::{usage_report, UsageError};
use crate::report::{ExitCode, Report};
use crate::save::save_sentence;

pub fn save_push_args(rest: &[String], json: bool) -> Result<Option<(&str, Vec<PathBuf>)>, Report> {
    let (mut sentence, mut path) = (false, false);
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--path" => {
                path = true;
                words.next();
            }
            word if word.starts_with("--path=") => path = true,
            _ => sentence = true,
        }
    }
    match (sentence, path) {
        (false, false) => Ok(None),
        (false, true) => Err(usage_report(&UsageError {
            verb: Some("save-push".to_string()),
            reason: "--path needs a sentence; with no sentence save-push saves nothing".to_string(),
            json,
        })),
        (true, _) => save_sentence(rest, json).map(Some).map_err(|report| match report.exit {
            ExitCode::Usage => usage_report(&UsageError {
                verb: Some("save-push".to_string()),
                reason: report.lines.into_iter().next().unwrap_or_default(),
                json,
            }),
            _ => Report { verb: "save-push".to_string(), ..report },
        }),
    }
}
