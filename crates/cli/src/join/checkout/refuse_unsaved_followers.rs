use verbs::report::Report;
use wuji_api::FoldersOps;
use wuji_types::{FolderError, Presence, UnsavedCounts, UnsavedOrSkipped};

use super::{parent_unsaved_report, ParentFollower};
use crate::upkeep::folders_error_report;

const VERB: &str = "join";

pub(crate) fn refuse_unsaved_followers<F: FoldersOps>(
    folders: &F,
    parent: &str,
    followers: &[ParentFollower],
) -> Result<(), Report> {
    for ParentFollower { path, .. } in followers {
        match folders.folder_unsaved(path, None).map_err(|error| folders_error_report(VERB, &error))? {
            UnsavedOrSkipped::Counts(UnsavedCounts { tracked: 0, untracked: 0 }) => {}
            UnsavedOrSkipped::Counts(_) => return Err(parent_unsaved_report(parent, path)),
            UnsavedOrSkipped::Skipped(presence) => {
                let why = match presence {
                    Presence::Unreachable { why } => why,
                    Presence::Present | Presence::Gone { .. } => "the folder is gone".to_string(),
                };
                return Err(folders_error_report(VERB, &FolderError::FolderUnreachable { path: path.clone(), why }));
            }
        }
    }
    Ok(())
}
