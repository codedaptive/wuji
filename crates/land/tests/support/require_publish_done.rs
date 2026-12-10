//! The PublishOutcome of publish_with_push_judged_recorded's Checked(Done), for ZIT cases run under REQUIRE_NONE; any other
//! answer (a refusal, RemoteBehind or RemoteDiverged) panics, so a fixture never takes one for a publish. Each target
//! that uses it includes this file as its `require_publish_done` module.

use land::{CheckedPublish, PublishJudged, PublishOutcome};

pub fn require_publish_done(answer: PublishJudged) -> PublishOutcome {
    match answer {
        PublishJudged::Checked(CheckedPublish::Done(outcome)) => outcome,
        other => panic!("the empty evidence rule must let publish go on: {other:?}"),
    }
}
