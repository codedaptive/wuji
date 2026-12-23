use super::HotfixJudged;
use crate::landing::{PublishError, PushResult, PushStepError};

pub(crate) fn judge_push_answer(
    answer: Result<PushResult, PushStepError>,
) -> Result<Result<PushResult, HotfixJudged>, PushStepError> {
    match answer {
        Ok(result) => Ok(Ok(result)),
        Err(PushStepError::Publish(PublishError::PushRefused { refname, refusal })) => {
            Ok(Err(HotfixJudged::PushRefused { refname, refusal }))
        }
        Err(error) => Err(error),
    }
}
