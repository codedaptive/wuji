use folders::FolderError;
use oplog::LockError;

use crate::report::{failure_report, Report};

pub(crate) fn folder_lock_fault(verb: &str, error: &FolderError) -> Option<Report> {
    let FolderError::Lock(LockError::BadName(id)) = error else {
        return None;
    };
    let mut report = failure_report(
        verb,
        &format!(
            "the folder id {id:?} cannot name a lock file: folders makes every id within the rule, so this is a \
             Wuji fault; nothing ran"
        ),
    );
    report.next = "report this line; nothing changed".to_string();
    Some(report)
}
