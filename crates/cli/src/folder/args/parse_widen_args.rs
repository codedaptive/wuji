//! The words of `ccwuji folder widen`, read into a FolderCommand::Widen.

use std::path::PathBuf;

use super::FolderCommand;

/// `folder widen <folder path> <path>...`: the folder, then at least one path, as `--paths` takes them. An empty or
/// dashed word is refused naming it; fewer than two words is refused naming what is needed.
pub(crate) fn parse_widen_args(words: &[String]) -> Result<FolderCommand, String> {
    if let Some(word) = words.iter().find(|word| word.is_empty() || word.starts_with('-')) {
        return Err(format!("unknown folder widen argument {word:?}"));
    }
    match words {
        [path, paths @ ..] if !paths.is_empty() => {
            Ok(FolderCommand::Widen { path: PathBuf::from(path), paths: paths.to_vec() })
        }
        _ => Err("folder widen needs <folder path> <path>...".to_string()),
    }
}
