// codechi:test rit
//! opened_backup_intent: each RemoteIntentOutcome as a row, with the refusal it makes and the record it carries.

use super::opened_backup_intent;
use crate::backup::BackupError;
use oplog::{MarkedRecord, OpPhase, OpRecord, OpResult, RemoteIntentOutcome};

fn found(phase: OpPhase) -> MarkedRecord {
    MarkedRecord {
        record: OpRecord {
            op_id: "op-7".to_string(),
            key: "land-backup:h1:op-7".to_string(),
            kind: "land-backup".to_string(),
            actor: "1@a".to_string(),
            reason: "r".to_string(),
            at: 3,
            phase,
            moves: Vec::new(),
            result: (phase == OpPhase::Done).then_some(OpResult::Moved),
        },
        values: Vec::new(),
        remote: Some("origin".to_string()),
    }
}

#[test]
fn opened_runs_the_push_repeated_and_already_open_refuse_with_the_found_record() {
    let rows = [
        (RemoteIntentOutcome::Opened(found(OpPhase::Intent)), "ok", None),
        (RemoteIntentOutcome::Repeated(found(OpPhase::Done)), "repeated", Some(found(OpPhase::Done).record)),
        (RemoteIntentOutcome::AlreadyOpen(found(OpPhase::Intent)), "open", Some(found(OpPhase::Intent).record)),
    ];
    for (outcome, expected, record) in rows {
        let (seen, carried) = match opened_backup_intent(outcome) {
            Ok(()) => ("ok", None),
            Err(BackupError::OpRepeated(r)) => ("repeated", Some(r)),
            Err(BackupError::IntentOpen(r)) => ("open", Some(r)),
            Err(other) => panic!("unexpected {other:?}"),
        };
        assert_eq!((seen, carried), (expected, record));
    }
}
