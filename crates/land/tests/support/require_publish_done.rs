//! The answer inside a checked publish's Done (publish_checked's PublishAnswer, or publish_with_push_checked's
//! PublishOutcome), for ZIT cases run under REQUIRE_NONE; any other answer panics, so a fixture never takes a refusal
//! for a publish. Each target that uses it includes this file as its `require_publish_done` module.

use land::CheckedPublish;
use std::fmt::Debug;

pub fn require_publish_done<T: Debug>(answer: CheckedPublish<T>) -> T {
    match answer {
        CheckedPublish::Done(done) => done,
        refused => panic!("the empty evidence rule must let publish go on: {refused:?}"),
    }
}
