use crate::contract::{commit, ref_op, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{IntentClose, OpPhase, RemoteIntentOutcome};

pub fn remote_intent_is_open_then_closed_then_repeated<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let tip = commit(git(&owner), &[], &[], "topic\n");
    let op = ref_op(&log, "refs/heads/topic", None, tip);
    assert!(matches!(log.open_remote_intent(&op, "origin").unwrap(), RemoteIntentOutcome::Opened(_)));
    assert!(matches!(log.open_remote_intent(&op, "origin").unwrap(), RemoteIntentOutcome::AlreadyOpen(_)));
    log.close_intent(&op.op_id, IntentClose::Done).unwrap();
    let marked = log.read_marked_log().unwrap();
    let last = marked.records.iter().rev().find(|record| record.record.op_id == op.op_id).unwrap();
    assert_eq!(last.record.phase, OpPhase::Done);
    assert!(matches!(log.open_remote_intent(&op, "origin").unwrap(), RemoteIntentOutcome::Repeated(_)));
}
