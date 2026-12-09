use land::{CheckedPublish, PublishAnswer, PublishError, PublishJudged, PublishOutcome};

/// What publish_in_child expects of a publish that went through: Checked(Done) with `answer` and `pushed`.
pub fn done(answer: PublishAnswer, pushed: bool) -> Result<PublishJudged, PublishError> {
    Ok(PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer, pushed })))
}
