// codechi:test zit
//! Display for PublishRecordedError: Publish shows the PublishError's own text; PushNotRecorded says pushed or refused
//! (SPEC-land 04's cli words) and names the open push intent.

use crate::landing::{PublishError, PublishRecordedError};

#[test]
fn each_answer_reads_as_the_spec_says() {
    let missing = PublishError::RemoteMissing { remote: "origin".to_string(), refname: "refs/heads/main".to_string() };
    let rows = [
        (
            PublishRecordedError::Publish(missing),
            "remote origin has no refs/heads/main to publish onto; nothing was published",
        ),
        (
            PublishRecordedError::PushNotRecorded { op_id: "op-7".to_string(), pushed: true },
            "the push ran (pushed) but the op log did not record it; push intent op-7 is still open",
        ),
        (
            PublishRecordedError::PushNotRecorded { op_id: "op-7".to_string(), pushed: false },
            "the push ran (refused) but the op log did not record it; push intent op-7 is still open",
        ),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter_map(|(error, text)| {
            let actual = error.to_string();
            (actual != text).then(|| format!("{error:?}: expected {text:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
