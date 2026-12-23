//! publish_judging: publish_with_gate under the repository's evidence rule, with a remote found away from expected
//! judged before it is taken in (SPEC-land 04, step 1); publish_with_push_judged_recorded maps its error. It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it answers through publish_with_gate and evidence_gate, which run git. Covered by
//! tests/publish_zit/catch_up.rs: behind_three_commits, behind_two_weeks_and_thirty_commits,
//! absent_remote_branch_is_created_only_with_catch_up, diverged_remote_is_not_pushed_or_backed_out_with_either_setting
//! and the two killed catch-up cases; and by tests/publish_zit/recorded.rs push_landed_close_failed and
//! push_refused_close_failed.

use crate::evidence::EvidenceRule;
use crate::landing::{
    evidence_gate, publish_with_gate, CheckedPublish, PublishError, PublishGate, PublishJudged, PushStepError,
    RemoteStand,
};
use crate::squash::LandRefs;
use gitio::Git;
use std::ops::ControlFlow;

pub(crate) fn publish_judging(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    rule: Option<&EvidenceRule>,
) -> Result<PublishJudged, PushStepError> {
    let Some(rule) = rule else {
        return Ok(PublishJudged::Checked(CheckedPublish::NoRule));
    };
    let gate = |at: PublishGate<'_>| -> Result<ControlFlow<PublishJudged>, PublishError> {
        let PublishGate::Stood { stand, expected } = at else {
            return Ok(evidence_gate(git, rule, at)?.map_break(PublishJudged::Checked));
        };
        let expected = expected.clone();
        Ok(ControlFlow::Break(match stand {
            RemoteStand::Behind { found } => PublishJudged::RemoteBehind { found: found.clone(), expected },
            RemoteStand::Diverged { found } => PublishJudged::RemoteDiverged { found: found.clone(), expected },
        }))
    };
    let answer = publish_with_gate(git, refs, actor, push, catch_up, gate)?;
    Ok(answer.map_or_else(|refused| refused, |outcome| PublishJudged::Checked(CheckedPublish::Done(outcome))))
}
