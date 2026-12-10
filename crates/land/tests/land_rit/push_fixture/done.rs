use land::{CheckedPublish, PublishAnswer, PublishJudged, PublishOutcome, PublishRecordedError};

/// What publish_in_child expects of a publish that went through: Checked(Done) with `answer` and `pushed`.
pub fn done(answer: PublishAnswer, pushed: bool) -> Result<PublishJudged, PublishRecordedError> {
    Ok(PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer, pushed })))
}
