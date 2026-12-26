use verbs::context::folder_record_of;
use wuji_types::FolderKind;

use super::{attempt_status_next, read_status, status_next};
use crate::join::RequestRun;
use crate::shell::ShellContext;

pub fn next_as_status(context: &ShellContext, run: &RequestRun, verb: &str) -> String {
    let kind = folder_record_of(run.folder).map(|record| record.kind);
    match (read_status(run.folder, &run.settings, &context.actor, verb), kind) {
        (Ok(state), Ok(FolderKind::Attempt(_))) => attempt_status_next(&state),
        (Ok(state), Ok(FolderKind::Request | FolderKind::Zone)) => status_next(&state),
        (Err(_), _) | (_, Err(_)) => "ccwuji status".to_string(),
    }
}
