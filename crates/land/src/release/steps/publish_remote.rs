use wuji_api::{GitRemote, LogOps};
use wuji_types::{OplogError, RemoteIntentOutcome};

use super::{push_close, push_intent_op, push_refs, push_store, ReleaseRun, RoundEnd, SettledCopy};
use crate::release::plan::{JudgedStore, ReleaseError, StoreWrite};

pub(crate) fn publish_remote<G, L>(
    git: &G,
    log: &L,
    run: &ReleaseRun,
    remote: &str,
    store: &JudgedStore,
    settled: &mut Vec<SettledCopy>,
) -> Result<(RoundEnd, StoreWrite), ReleaseError>
where
    G: ?Sized + GitRemote,
    L: LogOps,
{
    let refs = push_refs(store);
    let op = push_intent_op(run, remote, &refs, log.unix_now());
    match log.open_remote_intent(&op, remote).map_err(ReleaseError::Oplog)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::AlreadyOpen(found) | RemoteIntentOutcome::Repeated(found) => {
            let (key, id, phase) = (found.record.key, found.record.op_id, found.record.phase);
            let why = format!("the push intent {key} is already in the op log: op {id}, phase {phase:?}");
            return Err(ReleaseError::Oplog(OplogError::StepRefused { why }));
        }
    }
    let pushed = push_store(git, &run.op_id, remote, store, &refs, settled);
    let landed = matches!(pushed.end, Ok((RoundEnd::Done, _)));
    log.close_intent(&run.op_id, push_close(&refs, landed, pushed.seen.as_deref())).map_err(ReleaseError::Oplog)?;
    pushed.end
}
