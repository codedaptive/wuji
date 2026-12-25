use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use verbs::report::OutValue;
use wuji_types::Oid;

pub(crate) fn fresh_replay(
    tip: &Oid,
    written: Option<(&[PathBuf], &Path)>,
    then: &str,
) -> (String, (String, OutValue)) {
    let short = tip.short_id();
    let (next, files, state) = match written {
        Some((files, state)) => {
            let files: BTreeSet<String> = files.iter().map(|file| file.display().to_string()).collect();
            let files: Vec<String> = files.into_iter().collect();
            let state = state.display().to_string();
            let next = format!(
                "put {} back as {short} has them (remove those it lacks), remove {state} by hand, then {then}",
                files.join(", ")
            );
            (next, OutValue::Texts(files), OutValue::Text(state))
        }
        None => {
            let next = format!(
                "put the files the paused replay wrote back as {short} has them (remove those it lacks), remove its \
                 state file by hand, then {then}"
            );
            (next, OutValue::Null, OutValue::Null)
        }
    };
    let value = OutValue::Object(vec![
        ("tip".to_string(), OutValue::Text(tip.to_string())),
        ("files".to_string(), files),
        ("state".to_string(), state),
    ]);
    (next, ("fresh_replay".to_string(), value))
}
