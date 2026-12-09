//! publish_with_push_judged: publish_with_gate under the repository's evidence rule, with a remote found away from
//! expected judged before it is taken in (SPEC-land 04, step 1). It takes no lock: the caller holds `land` and has
//! run recover.
//! No unit test: it answers through publish_with_gate and evidence_gate, which run git. Covered by
//! tests/publish_zit/catch_up.rs: behind_three_commits, behind_two_weeks_and_thirty_commits,
//! absent_remote_branch_is_created_only_with_catch_up, diverged_remote_is_not_pushed_or_backed_out_with_either_setting
//! and the two killed catch-up cases.

use crate::evidence::EvidenceRule;
use crate::landing::{
    evidence_gate, publish_with_gate, CheckedPublish, Judging, PublishError, PublishGate, PublishJudged, RemoteStand,
};
use crate::squash::LandRefs;
use gitio::Git;
use std::ops::ControlFlow;

/// No rule: Checked(NoRule), with nothing read or written. Otherwise publish_with_gate with Judging::On { catch_up },
/// whose gate is evidence_gate (its refusals answered as Checked) except where the judged remote stands, which it
/// answers at once with nothing pushed or moved, no push intent left open and the landing kept: a remote behind expected
/// at `found` (absent included) is RemoteBehind { found, expected }, one diverged from it RemoteDiverged { found,
/// expected }. With `catch_up` a remote behind is instead caught up: the evidence gate is asked as for a plain push,
/// then one push of new leased at `found` (creating the branch when absent) carries the local origin's unpushed
/// commits with it, and the landing is published. A remote that contains expected is taken in as
/// publish_with_push_checked takes it (OriginMoved). With `push` off, or the remote at expected or at or past new,
/// the answer is publish_with_push_checked's, as Checked. A git failure reading the evidence is Git.
pub fn publish_with_push_judged(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    rule: Option<&EvidenceRule>,
) -> Result<PublishJudged, PublishError> {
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
    let answer = publish_with_gate(git, refs, actor, push, Judging::On { catch_up }, gate)?;
    Ok(answer.map_or_else(|refused| refused, |outcome| PublishJudged::Checked(CheckedPublish::Done(outcome))))
}
