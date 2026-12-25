use std::path::Path;

use verbs::report::Report;
use wuji_types::{FolderError, SnapshotTarget};

use crate::upkeep::folders_error_report;

pub fn request_of_target<'a>(
    target: &'a SnapshotTarget,
    folder: &Path,
    verb: &str,
) -> Result<(&'a str, &'a str, &'a str), Report> {
    match target {
        SnapshotTarget::Request { zone, request, actor, .. } => {
            Ok((zone.as_str(), request.as_str(), actor.as_str()))
        }
        SnapshotTarget::Checkout { .. } => {
            Err(folders_error_report(verb, &FolderError::CheckoutFolder { path: folder.to_path_buf() }))
        }
    }
}
