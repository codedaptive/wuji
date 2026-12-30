use std::io::{self, ErrorKind};
use std::path::Path;

use verbs::config::{add_merge_pairs, config_refusal, default_config, toml_refusal_text, ConfigError};
use verbs::report::{failure_report, ExitCode, Report};

use super::{
    install_merge_toml, legacy_merge_toml_path, merge_config_file, merge_toml_document, merge_toml_pairs,
    select_merge_toml,
};

const VERB: &str = "config-relocate";

pub fn relocate_merge_toml(common: &Path) -> Report {
    let legacy = legacy_merge_toml_path(common);
    let bytes = match std::fs::read(&legacy) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let line = format!("there is nothing to relocate: {} does not exist", legacy.display());
            return done("nothing", line);
        }
        Err(error) => return refused(&legacy, &error.to_string()),
    };
    let file = merge_config_file(common);
    let current = match merge_toml_document(&file) {
        Some(current) => current,
        None => match install_merge_toml(file.path(), &bytes) {
            Ok(None) => return done("relocated", format!("copied to {}", file.path().display())),
            Ok(Some(occupied)) => match merge_toml_document(&file) {
                Some(winner) => winner,
                None => return failed(file.path(), &occupied),
            },
            Err(error) => return failed(file.path(), &error),
        },
    };
    let pairs = std::str::from_utf8(&bytes).map_err(|error| error.to_string()).and_then(merge_toml_pairs);
    if let Err(reason) = add_merge_pairs(&mut default_config(), Some(pairs.clone())) {
        return refused(&legacy, &reason);
    }
    if let Err(reason) = &current {
        return refused(file.path(), reason);
    }
    let (path, selected) = select_merge_toml((legacy, Some(pairs)), (file.path().to_owned(), Some(current)));
    match selected {
        Some(Err(reason)) => Report {
            outcome: "refused".into(),
            ..refused(&path, &reason)
        },
        _ => done("already-relocated", format!("{} is already relocated", path.display())),
    }
}

fn refused(path: &Path, reason: &str) -> Report {
    config_refusal(VERB, &ConfigError { reason: toml_refusal_text(path, reason) }, path)
}

fn failed(target: &Path, error: &io::Error) -> Report {
    failure_report(VERB, &format!("{}: {error}", target.display()))
}

fn done(outcome: &str, line: String) -> Report {
    Report {
        verb: VERB.into(),
        exit: ExitCode::Done,
        outcome: outcome.into(),
        lines: vec![line],
        owner: None,
        next: "nothing to do".into(),
        fields: Vec::new(),
    }
}
