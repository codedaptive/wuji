use wuji_types::{CheckedPublish, PublishAnswer, PublishJudged, PublishOutcome, PublishRecordedError};

pub fn done(answer: PublishAnswer, pushed: bool) -> Result<PublishJudged, PublishRecordedError> {
    Ok(PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer, pushed })))
}
