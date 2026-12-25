use wuji_types::{BackupError, RemoteIntentOutcome};

pub(crate) fn opened_backup_intent(outcome: RemoteIntentOutcome) -> Result<(), BackupError> {
    match outcome {
        RemoteIntentOutcome::Opened(_) => Ok(()),
        RemoteIntentOutcome::Repeated(found) => Err(BackupError::OpRepeated(found.record)),
        RemoteIntentOutcome::AlreadyOpen(found) => Err(BackupError::IntentOpen(found.record)),
    }
}
