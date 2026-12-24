use crate::{held_oplog::held_oplog, intent::intent, LogMemory};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{MarkedRecord, Op, OplogError, RemoteIntentOutcome};

pub(crate) fn open_remote_intent<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, op: &Op, remote: &str,
) -> Result<RemoteIntentOutcome, OplogError> {
    log.check_failure("open_remote_intent")?;
    held_oplog(log, &op.key, || {
        if let Some(outcome) = wuji_types::remote_intent_verdict(&log.lock().records, &op.key) {
            return Ok(outcome);
        }
        wuji_types::check_ref_names(&op.moves, |name| log.git.check_ref_format(name))?;
        let opened = MarkedRecord { remote: Some(remote.into()), ..intent(op, &[]) };
        log.lock().records.push(opened.clone());
        Ok(RemoteIntentOutcome::Opened(opened))
    })
}
