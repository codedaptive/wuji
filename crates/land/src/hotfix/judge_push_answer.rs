use super::{HotfixJudged, HotfixRefusal};
use crate::landing::{PublishError, PushResult, PushStepError};

pub(crate) fn judge_push_answer(
    answer: Result<Result<PushResult, (String, HotfixRefusal)>, PushStepError>,
) -> Result<Result<PushResult, HotfixJudged>, PushStepError> {
    match answer {
        Ok(Ok(result)) => Ok(Ok(result)),
        Ok(Err((refname, refusal))) => Ok(Err(HotfixJudged::PushRefused { refname, refusal })),
        Err(PushStepError::Publish(PublishError::PushRefused { refname, refusal })) => {
            Ok(Err(HotfixJudged::PushRefused { refname, refusal: HotfixRefusal::Push(refusal) }))
        }
        Err(error) => Err(error),
    }
}
