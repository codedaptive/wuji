//! From<PushStepError> for PublishError: Publish's error comes back unchanged; NotRecorded becomes Oplog carrying the
//! very close error it was given.

use crate::landing::{PublishError, PushStepError};
use oplog::OplogError;

/// The answer in words, naming what each expected arm carries.
fn described(error: PublishError) -> String {
    match error {
        PublishError::RemoteMissing { remote, refname } => format!("RemoteMissing {remote} {refname}"),
        PublishError::Oplog(OplogError::UnknownOp { op_id }) => format!("Oplog UnknownOp {op_id}"),
        other => format!("another answer: {other:?}"),
    }
}

#[test]
fn a_push_step_error_maps_to_the_publish_error_the_old_forms_answer() {
    let rows = [
        (
            PushStepError::Publish(PublishError::RemoteMissing {
                remote: "origin".to_string(),
                refname: "refs/heads/main".to_string(),
            }),
            "RemoteMissing origin refs/heads/main",
        ),
        (
            PushStepError::NotRecorded {
                op_id: "op-9".to_string(),
                pushed: true,
                error: OplogError::UnknownOp { op_id: "op-3".to_string() },
            },
            "Oplog UnknownOp op-3",
        ),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter_map(|(step, expected)| {
            let actual = described(PublishError::from(step));
            (actual != expected).then(|| format!("expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
