//! Assert the checked publish reached its operation; retain the existing metadata/recovery outcome oracle.
use land::{CheckedPublish, PublishAnswer, PublishOutcome};

pub fn require_publish_done(answer: CheckedPublish<PublishOutcome>) -> PublishAnswer {
    match answer {
        CheckedPublish::Done(done) => done.answer,
        refused => panic!("fixture evidence rule must allow publish: {refused:?}"),
    }
}
