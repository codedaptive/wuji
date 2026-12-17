// codechi:test rit
//! source(): the wrapped PublishError for Publish; none for PushNotRecorded.

use crate::landing::{PublishError, PublishRecordedError};
use oplog::OplogError;
use std::error::Error;

#[test]
fn publish_source_is_the_inner_publish_error() {
    let error = PublishRecordedError::Publish(PublishError::Oplog(OplogError::UnknownOp { op_id: "op-3".to_string() }));
    let op_id = error.source().and_then(|s| s.downcast_ref::<PublishError>()).map(|e| match e {
        PublishError::Oplog(OplogError::UnknownOp { op_id }) => op_id.as_str(),
        _ => "another variant",
    });
    assert_eq!(op_id, Some("op-3"));
}

#[test]
fn push_not_recorded_has_no_source() {
    let error = PublishRecordedError::PushNotRecorded { op_id: "op-7".to_string(), pushed: true };
    assert!(error.source().is_none());
}
