use std::path::PathBuf;

use super::{parse_folder_args, FolderCommand};

pub(crate) fn given_folder(rest: &[String]) -> Option<PathBuf> {
    match parse_folder_args(rest).ok()? {
        FolderCommand::Release { path }
        | FolderCommand::Widen { path, .. }
        | FolderCommand::Narrow { path }
        | FolderCommand::Refresh { path, .. }
        | FolderCommand::Remove { path, .. } => Some(path),
        _ => None,
    }
}
