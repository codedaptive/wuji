// codechi:test zut
use super::{judge_push_answer, HotfixJudged};
use crate::origin::HotfixRefusal;
use crate::landing::{PublishError, PushResult, PushStepError};
use wuji_types::PushRefusal;

#[test]
fn judge_push_answer_rows() {
    let cases = [
        ("pushed", Ok(PushResult::Pushed), Ok(Ok(PushResult::Pushed))),
        (
            "guard refusal",
            Err(PushStepError::Publish(PublishError::PushRefused {
                refname: "refs/heads/main".into(),
                refusal: HotfixRefusal::Guard("origin guard refused main".into()),
            })),
            Ok(Err(HotfixJudged::PushRefused {
                refname: "refs/heads/main".into(),
                refusal: HotfixRefusal::Guard("origin guard refused main".into()),
            })),
        ),
        (
            "remote refusal",
            Err(PushStepError::Publish(PublishError::PushRefused {
                refname: "refs/heads/main".into(),
                refusal: HotfixRefusal::Push(PushRefusal::Hook),
            })),
            Ok(Err(HotfixJudged::PushRefused {
                refname: "refs/heads/main".into(),
                refusal: HotfixRefusal::Push(PushRefusal::Hook),
            })),
        ),
        (
            "not recorded",
            Err(PushStepError::NotRecorded { op_id: "op-1".into(), pushed: true }),
            Err(("op-1", true)),
        ),
    ];
    for (label, answer, expected) in cases {
        match (judge_push_answer(answer), expected) {
            (Ok(actual), Ok(want)) => assert_eq!(actual, want, "{label}"),
            (Err(PushStepError::NotRecorded { op_id, pushed }), Err(want)) => {
                assert_eq!((op_id.as_str(), pushed), want, "{label}");
            }
            (actual, want) => panic!("{label}: got {actual:?}, expected {want:?}"),
        }
    }
}
