//! opened_backup_intent: what a backup does with open_remote_intent's answer.
//! opened_backup_intent_tests cover it. Both refusals are unreachable through backup, which opens each run under a
//! fresh op id, so this seam is where they are proved.

use crate::backup::BackupError;
use oplog::RemoteIntentOutcome;

/// Opened: the push may run. Repeated: OpRepeated with the done record. AlreadyOpen: IntentOpen with the open
/// intent's record. Either refusal means nothing is pushed.
pub(crate) fn opened_backup_intent(outcome: RemoteIntentOutcome) -> Result<(), BackupError> {
    match outcome {
        RemoteIntentOutcome::Opened(_) => Ok(()),
        RemoteIntentOutcome::Repeated(found) => Err(BackupError::OpRepeated(found.record)),
        RemoteIntentOutcome::AlreadyOpen(found) => Err(BackupError::IntentOpen(found.record)),
    }
}
