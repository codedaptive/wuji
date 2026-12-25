use wuji_types::{CheckedPublish, PublishJudged, PublishOutcome};

pub fn require_publish_done(answer: PublishJudged) -> PublishOutcome {
    match answer {
        PublishJudged::Checked(CheckedPublish::Done(outcome)) => outcome,
        other => panic!("the empty evidence rule must let publish go on: {other:?}"),
    }
}
