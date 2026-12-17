//! The two folder verbs that take --start share one flag reader.

use std::path::PathBuf;

use super::{folder_positional, FolderCommand};

/// Zone takes a path and an optional --start. Restart takes no path and requires --start.
/// Both accept `--start <commit>` or `--start=<commit>` at
/// most once; a missing or empty value, or one starting with "-", is refused. The other words go to
/// folder_positional, which refuses an empty word, any other dashed word, a word too many or a missing one.
pub(crate) fn parse_zone_args(words: &[String], restart: bool) -> Result<FolderCommand, String> {
    let (rest, start) = start_args(words)?;
    if restart {
        let [zone] = folder_positional("restart", ["<zone>"], &rest)?;
        let start = start.ok_or_else(|| "folder restart needs --start <commit>".to_string())?;
        return Ok(FolderCommand::Restart { zone: zone.to_string(), start });
    }
    let [zone, path] = folder_positional("zone", ["<zone>", "<path>"], &rest)?;
    Ok(FolderCommand::Zone { zone: zone.to_string(), path: PathBuf::from(path), start })
}

fn start_args(words: &[String]) -> Result<(Vec<String>, Option<String>), String> {
    let (mut start, mut rest) = (None, Vec::new());
    let mut words = words.iter();
    while let Some(word) = words.next() {
        let value = match (word.as_str(), word.strip_prefix("--start=")) {
            ("--start", _) => words.next().map(String::as_str),
            (_, Some(value)) => Some(value),
            _ => {
                rest.push(word.clone());
                continue;
            }
        };
        match value {
            None | Some("") => return Err("--start needs a commit".to_string()),
            Some(value) if value.starts_with('-') => return Err(format!("--start needs a commit, not {value:?}")),
            Some(_) if start.is_some() => return Err("--start is given twice".to_string()),
            Some(value) => start = Some(value.to_string()),
        }
    }
    Ok((rest, start))
}
