use std::iter::from_fn;
use std::path::PathBuf;

use verbs::args::dash_led;

use super::{folder_positional, FolderCommand};

pub(crate) fn parse_new_args(words: &[String]) -> Result<FolderCommand, String> {
    let (mut parent, mut branch, mut paths) = (None, None, None);
    let mut named = Vec::new();
    let mut words = words.iter().peekable();
    while let Some(word) = words.next() {
        let (flag, value) = match word.split_once('=') {
            Some((flag, value)) => (flag, Some(value)),
            None => (word.as_str(), None),
        };
        match (flag, value) {
            ("--parent", _) => {
                set_branch(&mut parent, flag, value.or_else(|| words.next().map(String::as_str)))?;
            }
            ("--branch", _) => {
                set_branch(&mut branch, flag, value.or_else(|| words.next().map(String::as_str)))?;
            }
            ("--paths", None) if paths.is_some() => return Err("--paths is given twice".to_string()),
            ("--paths", None) => {
                let given: Vec<String> =
                    from_fn(|| words.next_if(|path| !path.is_empty() && !path.starts_with('-'))).cloned().collect();
                if given.is_empty() {
                    return Err("--paths needs at least one path".to_string());
                }
                paths = Some(given);
            }
            _ => named.push(word.clone()),
        }
    }
    let [path] = folder_positional("new", ["<path>"], &named)?;
    Ok(FolderCommand::New {
        path: PathBuf::from(path),
        parent: parent.ok_or("folder new needs --parent <branch>")?,
        branch: branch.ok_or("folder new needs --branch <branch>")?,
        paths: paths.ok_or("folder new needs --paths <path>...")?,
    })
}

fn set_branch(slot: &mut Option<String>, flag: &str, value: Option<&str>) -> Result<(), String> {
    match value {
        None | Some("") => Err(format!("{flag} needs a branch")),
        Some(value) if dash_led(value) => Err(format!("{flag} needs a branch, not {value:?}")),
        Some(_) if slot.is_some() => Err(format!("{flag} is given twice")),
        Some(value) => {
            *slot = Some(value.to_string());
            Ok(())
        }
    }
}
