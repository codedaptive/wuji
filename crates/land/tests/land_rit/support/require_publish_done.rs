//! The PublishOutcome of publish_with_push_judged_recorded's Checked(Done); any other answer (a refusal, RemoteBehind or
//! RemoteDiverged) panics, so a fixture never silently accepts one.
use land::{CheckedPublish, PublishJudged, PublishOutcome};

pub fn require_publish_done(answer: PublishJudged) -> PublishOutcome {
    match answer {
        PublishJudged::Checked(CheckedPublish::Done(outcome)) => outcome,
        other => panic!("fixture evidence rule must allow publish: {other:?}"),
    }
}
