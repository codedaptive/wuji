//! From<PushStepError> for PublishRecordedError: Publish's error comes back unchanged inside Publish; NotRecorded
//! becomes PushNotRecorded with its op ID and whether the remote took new.

use crate::landing::{PublishError, PublishRecordedError, PushStepError};
use oplog::OplogError;

/// The answer in words, naming what each expected arm carries.
fn described(error: PublishRecordedError) -> String {
    match error {
        PublishRecordedError::Publish(PublishError::RemoteMissing { remote, refname }) => {
            format!("Publish RemoteMissing {remote} {refname}")
        }
        PublishRecordedError::PushNotRecorded { op_id, pushed } => format!("PushNotRecorded {op_id} {pushed}"),
        other => format!("another answer: {other:?}"),
    }
}

fn not_recorded(pushed: bool) -> PushStepError {
    let error = OplogError::UnknownOp { op_id: "op-3".to_string() };
    PushStepError::NotRecorded { op_id: "op-9".to_string(), pushed, error }
}

#[test]
fn a_push_step_error_maps_to_the_recorded_answer() {
    let rows = [
        (
            PushStepError::Publish(PublishError::RemoteMissing {
                remote: "origin".to_string(),
                refname: "refs/heads/main".to_string(),
            }),
            "Publish RemoteMissing origin refs/heads/main",
        ),
        (not_recorded(true), "PushNotRecorded op-9 true"),
        (not_recorded(false), "PushNotRecorded op-9 false"),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter_map(|(step, expected)| {
            let actual = described(PublishRecordedError::from(step));
            (actual != expected).then(|| format!("expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
