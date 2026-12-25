use crate::landing::{evidence_gate, publish_with_gate, PublishGate, PushStepError, RemoteStand};
use std::ops::ControlFlow;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{CheckedPublish, EvidenceRule, LandRefs, PublishError, PublishJudged};

#[allow(clippy::too_many_arguments)]
pub(crate) fn publish_judging<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitRemote + GitFolder,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    fs: &dyn FileSystem,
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
    let answer = publish_with_gate(git, log, origin, fs, refs, actor, push, catch_up, gate)?;
    Ok(answer.map_or_else(|refused| refused, |outcome| PublishJudged::Checked(CheckedPublish::Done(outcome))))
}
