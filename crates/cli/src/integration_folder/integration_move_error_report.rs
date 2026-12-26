use std::path::Path;

use wuji_types::{FolderError, Oid};

use super::{folder_move_refusal_report, integration_move_lock_report, MoveBlock, RefusedMoveNext};
use crate::folder::{folder_error_fields, folder_error_owner, folder_refusal, folder_refusal_outcome};
use verbs::folder::folder_error_why;
use verbs::report::{Holder, Report};

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub(crate) fn integration_move_error_report(
    verb: &str,
    done: &str,
    path: &Path,
    old: &Oid,
    new: &Oid,
    error: FolderError,
    repeat: &str,
    then: RefusedMoveNext,
) -> Report {
    if let Some(report) = integration_move_lock_report(verb, done, &error) {
        return report;
    }
    let owner = folder_error_owner(&error, false, Holder::Request);
    if let FolderError::RemovedMeanwhile { .. } = &error {
        if let Some((exit, next)) = folder_refusal(&error, false) {
            let mut lines = vec![done.to_string()];
            lines.extend(folder_error_why(&error));
            return Report {
                verb: verb.to_string(),
                exit,
                outcome: folder_refusal_outcome(&error).into(),
                lines,
                owner,
                next,
                fields: folder_error_fields(&error),
            };
        }
    }
    let report = folder_move_refusal_report(verb, done, path, old, new, &block(error), repeat, then);
    Report { owner: owner.or(report.owner), ..report }
}

fn block(error: FolderError) -> MoveBlock {
    let why = match error {
        FolderError::MoveRefused { paths, .. } => return MoveBlock::Paths(paths),
        FolderError::Git(_) => "git could not move its files and index".to_string(),
        FolderError::Oplog(_) => "the op log could not record the move".to_string(),
        FolderError::DiskProbe { path, reason } => {
            format!("the free disk at {} could not be read: {reason}", path.display())
        }
        other => folder_error_why(&other).join("; "),
    };
    MoveBlock::Other(why)
}
